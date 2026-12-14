use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Instant;

use chrono::Utc;
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use thiserror::Error;

use crate::classifier::{classify_model, merge_model, ClassificationInput, SourceTimes};
use crate::models::{
    settings::AppSettings, ModelRecord, SourceHealth, SourceStatus, Summary, SyncInfo,
};
use crate::notifications::notify_changes;
use crate::services::change_detection::detect_changes;
use crate::services::http::HttpClient;
use crate::services::sources::{
    acquire_console, acquire_docs, acquire_models, age_seconds, merge_health,
};
use crate::storage::{SnapshotRecord, Storage};

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("a synchronization is already running")]
    AlreadyRunning,
    #[error("models source is unavailable: {0}")]
    ModelsUnavailable(String),
    #[error("the new catalog was rejected as implausibly incomplete: {0}")]
    QualityGate(String),
    #[error("Console limits are unavailable and no cached copy exists: {0}")]
    ConsoleUnavailable(String),
    #[error("storage error: {0}")]
    Storage(String),
}

impl From<crate::storage::StorageError> for SyncError {
    fn from(error: crate::storage::StorageError) -> Self {
        SyncError::Storage(error.to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    pub model_count: usize,
    pub changes_detected: usize,
    pub warnings: Vec<String>,
    pub used_cached_sources: bool,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProgress {
    pub stage: String,
    pub message: String,
    pub percent: u8,
    pub at: String,
}

pub struct SyncManager {
    storage: Arc<Storage>,
    http: HttpClient,
    in_progress: AtomicBool,
    settings: RwLock<AppSettings>,
}

impl SyncManager {
    pub fn new(
        storage: Arc<Storage>,
        http: HttpClient,
        settings: AppSettings,
    ) -> Result<Self, String> {
        Ok(Self {
            storage,
            http,
            in_progress: AtomicBool::new(false),
            settings: RwLock::new(settings.sanitized()),
        })
    }

    pub fn storage(&self) -> &Arc<Storage> {
        &self.storage
    }

    pub fn settings(&self) -> AppSettings {
        self.settings
            .read()
            .map(|settings| settings.clone())
            .unwrap_or_default()
    }

    pub fn update_settings(&self, settings: AppSettings) -> Result<AppSettings, String> {
        let settings = settings.sanitized();
        self.storage
            .save_settings(&settings)
            .map_err(|error| error.to_string())?;
        if let Ok(mut current) = self.settings.write() {
            *current = settings.clone();
        }
        Ok(settings)
    }

    pub fn is_in_progress(&self) -> bool {
        self.in_progress.load(Ordering::SeqCst)
    }

    pub fn should_sync(&self) -> bool {
        let settings = self.settings();
        let interval_seconds = settings.refresh_interval_minutes.saturating_mul(60) as i64;

        let last_success_age = self
            .storage
            .load_latest_snapshot()
            .ok()
            .flatten()
            .and_then(|snapshot| age_seconds(&snapshot.captured_at))
            .or_else(|| {
                self.storage
                    .load_last_sync_info()
                    .ok()
                    .flatten()
                    .and_then(|info| info.last_success_at)
                    .and_then(|timestamp| age_seconds(&timestamp))
            });

        if last_success_age.is_some_and(|age| age < interval_seconds) {
            return false;
        }

        let failed_recently = self
            .storage
            .load_last_sync_info()
            .ok()
            .flatten()
            .filter(|info| !info.last_attempt_ok)
            .and_then(|info| info.last_attempt_at)
            .and_then(|timestamp| age_seconds(&timestamp))
            .is_some_and(|age| age < 300);
        !failed_recently
    }

    pub async fn sync(&self, app: Option<&AppHandle>) -> Result<SyncReport, SyncError> {
        let _guard = InFlightGuard::acquire(&self.in_progress)?;
        let started = Instant::now();
        let attempt_at = Utc::now().to_rfc3339();
        emit_progress(app, "models", "Fetching the public Go model catalog…", 8);

        let models = match acquire_models(&self.http, &self.storage).await {
            Ok(models) if !models.used_cache => models,
            Ok(models) => {
                let message = models
                    .warnings
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "Models API unavailable; cached data preserved.".into());
                self.record_failure(app, vec![models.health], &message, started, true)?;
                return Err(SyncError::ModelsUnavailable(message));
            }
            Err(failure) => {
                self.record_failure(app, vec![failure.health], &failure.message, started, false)?;
                return Err(SyncError::ModelsUnavailable(failure.message));
            }
        };

        emit_progress(
            app,
            "limits",
            "Reading Console limits and Go documentation…",
            32,
        );
        let previous = self.storage.load_latest_snapshot()?;
        let (console_result, docs_result) = tokio::join!(
            acquire_console(&self.http, &self.storage),
            acquire_docs(&self.http, &self.storage)
        );

        let mut health = vec![models.health.clone()];
        let mut warnings = models.warnings.clone();
        let console = match console_result {
            Ok(console) => {
                health.push(console.health.clone());
                warnings.extend(console.warnings);
                Some(console.data)
            }
            Err(failure) => {
                health.push(failure.health);
                warnings.push(failure.message.clone());
                if previous.is_some() {
                    let message = "Console limits are unavailable and no cached copy exists; the last valid snapshot was preserved.";
                    self.record_failure(app, health, message, started, false)?;
                    return Err(SyncError::ConsoleUnavailable(failure.message));
                }
                None
            }
        };
        let docs = match docs_result {
            Ok(docs) => {
                health.push(docs.health.clone());
                warnings.extend(docs.warnings);
                Some(docs.data)
            }
            Err(failure) => {
                health.push(failure.health);
                warnings.push(failure.message);
                None
            }
        };

        emit_progress(
            app,
            "classify",
            "Classifying pricing, limits and availability…",
            62,
        );
        let models_observed_at = models.data.observed_at.clone();
        let console_observed_at = console.as_ref().map(|console| console.observed_at.clone());
        let docs_observed_at = docs.as_ref().map(|docs| docs.observed_at.clone());
        let source_times = SourceTimes {
            models: &models_observed_at,
            console: console_observed_at.as_deref(),
            docs: docs_observed_at.as_deref(),
        };

        let mut merged_models = Vec::with_capacity(models.data.models.len());
        for raw in &models.data.models {
            let console_row = console
                .as_ref()
                .and_then(|console| console.rows.get(&raw.id));
            let input = ClassificationInput {
                model: raw,
                console_row,
                console: console.as_ref(),
                docs: docs.as_ref(),
                source_times,
            };
            let classification = classify_model(&input);
            merged_models.push(merge_model(raw, classification, &models_observed_at));
        }
        merged_models.sort_by_key(|model| model.name.to_lowercase());

        if console.is_none() {
            if let Some(previous) = &previous {
                let retained = retain_previous_unlimited(&mut merged_models, &previous.models);
                if retained > 0 {
                    warnings.push(format!(
                        "Console limits were unavailable; retained {retained} previously confirmed unlimited classification(s)."
                    ));
                }
            }
        }
        if docs.is_none() {
            if let Some(previous) = &previous {
                let retained = retain_previous_campaign(&mut merged_models, &previous.models);
                if retained > 0 {
                    warnings.push(format!(
                        "Go documentation was unavailable; retained {retained} previously known campaign classification(s)."
                    ));
                }
            }
        }

        if let Some(previous) = &previous {
            if merged_models.len().saturating_mul(2) < previous.models.len() {
                let message = format!(
                    "received {} models but the last valid snapshot has {}",
                    merged_models.len(),
                    previous.models.len()
                );
                let mut health = health;
                if let Some(models_health) = health
                    .iter_mut()
                    .find(|entry| entry.source == crate::models::SourceKind::ModelsEndpoint)
                {
                    models_health.status = SourceStatus::Stale;
                    models_health.last_success_at = Some(previous.captured_at.clone());
                    models_health.age_seconds = age_seconds(&previous.captured_at);
                    models_health.item_count = Some(previous.models.len());
                    models_health.message =
                        Some(format!("Rejected incomplete response: {message}"));
                }
                self.record_failure(app, health, &message, started, true)?;
                return Err(SyncError::QualityGate(message));
            }
        }

        emit_progress(app, "persist", "Saving a verified snapshot…", 86);
        let now = Utc::now().to_rfc3339();
        let summary = Summary::from_models(&merged_models);
        let changes = previous
            .as_ref()
            .map(|previous| detect_changes(&previous.models, &merged_models, &now))
            .unwrap_or_default();
        let used_cached_sources = health
            .iter()
            .any(|entry| entry.status == SourceStatus::Stale);

        let snapshot = SnapshotRecord {
            id: 0,
            captured_at: now.clone(),
            models: merged_models.clone(),
            summary: summary.clone(),
            source_health: health.clone(),
            warnings: warnings.clone(),
        };
        let duration_ms = started.elapsed().as_millis() as u64;
        let sync_info = SyncInfo {
            last_success_at: Some(now.clone()),
            last_attempt_at: Some(attempt_at),
            last_attempt_ok: true,
            model_count: merged_models.len(),
            changes_detected: changes.len(),
            duration_ms,
            warnings: warnings.clone(),
            used_cached_models: false,
        };
        let (_, assigned_changes) = self.storage.save_sync(&snapshot, &changes, &sync_info)?;
        let _ = self.storage.save_source_health(&health);

        if let Some(app) = app {
            let settings = self.settings();
            if let Err(error) = notify_changes(app, &settings, &assigned_changes) {
                warnings.push(error);
            }
        }

        emit_progress(app, "complete", "Synchronization complete.", 100);
        let report = SyncReport {
            model_count: merged_models.len(),
            changes_detected: assigned_changes.len(),
            warnings,
            used_cached_sources,
            duration_ms,
        };
        if let Some(app) = app {
            let _ = app.emit("sync://completed", &report);
        }
        Ok(report)
    }

    fn record_failure(
        &self,
        app: Option<&AppHandle>,
        current_health: Vec<SourceHealth>,
        message: &str,
        started: Instant,
        used_cache: bool,
    ) -> Result<(), SyncError> {
        let previous = self.storage.load_latest_snapshot()?;
        let previous_health = self
            .storage
            .load_source_health()?
            .or_else(|| {
                previous
                    .as_ref()
                    .map(|snapshot| snapshot.source_health.clone())
            })
            .unwrap_or_default();
        let health = merge_health(&previous_health, current_health);
        let _ = self.storage.save_source_health(&health);

        let mut info = self.storage.load_last_sync_info()?.unwrap_or_default();
        if info.last_success_at.is_none() {
            info.last_success_at = previous
                .as_ref()
                .map(|snapshot| snapshot.captured_at.clone());
        }
        info.last_attempt_at = Some(Utc::now().to_rfc3339());
        info.last_attempt_ok = false;
        info.duration_ms = started.elapsed().as_millis() as u64;
        info.warnings = vec![message.to_string()];
        info.used_cached_models = used_cache;
        let _ = self.storage.save_last_sync_info(&info);

        if let Some(app) = app {
            emit_progress(Some(app), "error", message, 100);
            #[derive(Clone, Serialize)]
            #[serde(rename_all = "camelCase")]
            struct Failed {
                message: String,
            }
            let _ = app.emit(
                "sync://failed",
                Failed {
                    message: message.to_string(),
                },
            );
        }
        Ok(())
    }
}

struct InFlightGuard<'a> {
    flag: &'a AtomicBool,
}

impl<'a> InFlightGuard<'a> {
    fn acquire(flag: &'a AtomicBool) -> Result<Self, SyncError> {
        flag.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map(|_| Self { flag })
            .map_err(|_| SyncError::AlreadyRunning)
    }
}

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        self.flag.store(false, Ordering::SeqCst);
    }
}

fn retain_previous_unlimited(current: &mut [ModelRecord], previous: &[ModelRecord]) -> usize {
    let previous_unlimited: std::collections::BTreeMap<&str, &ModelRecord> = previous
        .iter()
        .filter(|model| model.usage.status == crate::models::UsageStatus::Unlimited)
        .map(|model| (model.id.as_str(), model))
        .collect();
    let mut retained = 0;
    for model in current {
        if model.usage.status != crate::models::UsageStatus::Unknown {
            continue;
        }
        if let Some(previous) = previous_unlimited.get(model.id.as_str()) {
            model.usage = previous.usage.clone();
            model.usage.reason = format!(
                "{} Console limits are currently unavailable, so the last confirmed classification is retained.",
                model.usage.reason
            );
            retained += 1;
        }
    }
    retained
}

fn retain_previous_campaign(current: &mut [ModelRecord], previous: &[ModelRecord]) -> usize {
    let previous_known: std::collections::BTreeMap<&str, &ModelRecord> = previous
        .iter()
        .filter(|model| model.campaign.status != crate::models::CampaignStatus::Unknown)
        .map(|model| (model.id.as_str(), model))
        .collect();
    let mut retained = 0;
    for model in current {
        if model.campaign.status != crate::models::CampaignStatus::Unknown {
            continue;
        }
        if let Some(previous) = previous_known.get(model.id.as_str()) {
            model.campaign = previous.campaign.clone();
            model.campaign.reason = format!(
                "{} Go documentation is currently unavailable, so the last known campaign status is retained.",
                model.campaign.reason
            );
            if model.availability.status == crate::models::AvailabilityStatus::Available
                && model.campaign.status == crate::models::CampaignStatus::LimitedTime
            {
                model.availability.status = crate::models::AvailabilityStatus::Temporary;
                model.availability.reason =
                    "A previously known limited-time campaign is retained while documentation is unavailable."
                        .to_string();
            }
            retained += 1;
        }
    }
    retained
}

fn emit_progress(app: Option<&AppHandle>, stage: &str, message: &str, percent: u8) {
    if let Some(app) = app {
        let _ = app.emit(
            "sync://progress",
            SyncProgress {
                stage: stage.into(),
                message: message.into(),
                percent,
                at: Utc::now().to_rfc3339(),
            },
        );
    }
}
