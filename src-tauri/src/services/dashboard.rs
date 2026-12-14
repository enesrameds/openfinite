use chrono::Utc;

use crate::models::{DashboardData, Freshness, SourceHealth, SourceKind, SourceStatus, SyncInfo};
use crate::services::sources::age_seconds;
use crate::services::sync::SyncManager;

pub fn build_dashboard(manager: &SyncManager) -> Result<DashboardData, String> {
    let storage = manager.storage();
    let snapshot = storage
        .load_latest_snapshot()
        .map_err(|error| error.to_string())?;
    let last_sync = storage
        .load_last_sync_info()
        .map_err(|error| error.to_string())?;
    let recent_changes = storage
        .load_recent_changes(12)
        .map_err(|error| error.to_string())?;
    let settings = manager.settings();

    let mut source_health = storage
        .load_source_health()
        .map_err(|error| error.to_string())?
        .or_else(|| {
            snapshot
                .as_ref()
                .map(|snapshot| snapshot.source_health.clone())
        })
        .unwrap_or_else(empty_health);

    let generated_at = Utc::now().to_rfc3339();
    let data_age_seconds = snapshot
        .as_ref()
        .and_then(|snapshot| age_seconds(&snapshot.captured_at));

    let mut stale_reasons = Vec::new();
    if snapshot.is_none() {
        stale_reasons.push("No cached model data yet".to_string());
    }
    let stale_after = (settings.refresh_interval_minutes as i64)
        .saturating_mul(60)
        .saturating_mul(2);
    if data_age_seconds.is_some_and(|age| age > stale_after) {
        stale_reasons.push("Cached data is older than two refresh intervals".to_string());
    }
    if last_sync.as_ref().is_some_and(|info| !info.last_attempt_ok) {
        stale_reasons.push("The last synchronization attempt failed".to_string());
    }
    if source_health
        .iter()
        .any(|health| !matches!(health.status, SourceStatus::Healthy))
    {
        stale_reasons.push("One or more sources are stale or unavailable".to_string());
    }

    // Recompute ages at read time so the UI never shows a frozen age.
    for health in &mut source_health {
        if let Some(last_success) = &health.last_success_at {
            health.age_seconds = age_seconds(last_success);
        }
    }

    let freshness = Freshness {
        data_age_seconds,
        stale: !stale_reasons.is_empty(),
        stale_reason: if stale_reasons.is_empty() {
            None
        } else {
            Some(stale_reasons.join(". "))
        },
    };

    let (models, summary) = match &snapshot {
        Some(snapshot) => (snapshot.models.clone(), snapshot.summary.clone()),
        None => (Vec::new(), Default::default()),
    };

    let last_sync = last_sync.or_else(|| {
        snapshot.as_ref().map(|snapshot| SyncInfo {
            last_success_at: Some(snapshot.captured_at.clone()),
            last_attempt_at: Some(snapshot.captured_at.clone()),
            last_attempt_ok: true,
            model_count: snapshot.models.len(),
            changes_detected: 0,
            duration_ms: 0,
            warnings: snapshot.warnings.clone(),
            used_cached_models: false,
        })
    });

    Ok(DashboardData {
        models,
        summary,
        recent_changes,
        source_health,
        last_sync,
        settings,
        sync_in_progress: manager.is_in_progress(),
        freshness,
        has_data: snapshot.is_some(),
        generated_at,
    })
}

fn empty_health() -> Vec<SourceHealth> {
    SourceKind::ALL
        .into_iter()
        .map(|source| SourceHealth {
            source,
            label: source.label().into(),
            url: source.url().into(),
            status: SourceStatus::Unavailable,
            last_success_at: None,
            age_seconds: None,
            item_count: None,
            message: Some("No source data has been cached yet.".into()),
        })
        .collect()
}
