// Source failures are cold-path values that carry a complete health record for
// the UI. Keeping them readable is more useful than boxing them.
#![allow(clippy::result_large_err)]

use chrono::{DateTime, Utc};

use crate::models::{SourceHealth, SourceKind, SourceStatus};
use crate::parser::{
    parse_console_page, parse_docs, parse_models_endpoint, ConsoleIntel, DocsIntel, ParsedModels,
};
use crate::services::http::{FetchError, HttpClient};
use crate::storage::{CachedSource, Storage};

#[derive(Debug, Clone)]
pub struct Acquired<T> {
    pub data: T,
    pub health: SourceHealth,
    pub used_cache: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SourceFailure {
    pub health: SourceHealth,
    pub message: String,
}

pub async fn acquire_models(
    http: &HttpClient,
    storage: &Storage,
) -> Result<Acquired<ParsedModels>, SourceFailure> {
    let source = SourceKind::ModelsEndpoint;
    match http.fetch_text(source.url()).await {
        Ok(fetched) => match parse_models_endpoint(&fetched.body) {
            Ok(parsed) => {
                let cached = CachedSource {
                    source: source.key().into(),
                    fetched_at: parsed.observed_at.clone(),
                    payload: fetched.body,
                    item_count: Some(parsed.models.len()),
                    note: Some(format!("HTTP {}", fetched.status)),
                };
                let _ = storage.save_source(&cached);
                Ok(Acquired {
                    health: healthy(source, parsed.observed_at.clone(), parsed.models.len()),
                    data: parsed,
                    used_cache: false,
                    warnings: Vec::new(),
                })
            }
            Err(error) => {
                fallback_models(storage, format!("Models API response was invalid: {error}"))
            }
        },
        Err(error) => fallback_models(storage, fetch_message(&error)),
    }
}

pub async fn acquire_console(
    http: &HttpClient,
    storage: &Storage,
) -> Result<Acquired<ConsoleIntel>, SourceFailure> {
    let source = SourceKind::ConsolePage;
    match http.fetch_text(source.url()).await {
        Ok(fetched) => match parse_console_page(&fetched.body) {
            Ok(mut intel) => {
                let cached = CachedSource {
                    source: source.key().into(),
                    fetched_at: intel.observed_at.clone(),
                    payload: fetched.body,
                    item_count: Some(intel.rows.len()),
                    note: Some(format!("HTTP {}", fetched.status)),
                };
                let _ = storage.save_source(&cached);
                let observed_at = intel.observed_at.clone();
                intel.observed_at = observed_at.clone();
                Ok(Acquired {
                    health: healthy(source, observed_at, intel.rows.len()),
                    data: intel,
                    used_cache: false,
                    warnings: Vec::new(),
                })
            }
            Err(error) => fallback_console(
                storage,
                format!("Console page could not be parsed: {error}"),
            ),
        },
        Err(error) => fallback_console(storage, fetch_message(&error)),
    }
}

pub async fn acquire_docs(
    http: &HttpClient,
    storage: &Storage,
) -> Result<Acquired<DocsIntel>, SourceFailure> {
    let source = SourceKind::Docs;
    match http.fetch_text(source.url()).await {
        Ok(fetched) => match parse_docs(&fetched.body) {
            Ok(mut intel) => {
                let cached = CachedSource {
                    source: source.key().into(),
                    fetched_at: intel.observed_at.clone(),
                    payload: fetched.body,
                    item_count: Some(intel.statements.len()),
                    note: Some(format!("HTTP {}", fetched.status)),
                };
                let _ = storage.save_source(&cached);
                let observed_at = intel.observed_at.clone();
                intel.observed_at = observed_at.clone();
                Ok(Acquired {
                    health: healthy(source, observed_at, intel.statements.len()),
                    data: intel,
                    used_cache: false,
                    warnings: Vec::new(),
                })
            }
            Err(error) => fallback_docs(
                storage,
                format!("Go documentation could not be parsed: {error}"),
            ),
        },
        Err(error) => fallback_docs(storage, fetch_message(&error)),
    }
}

fn fallback_models(
    storage: &Storage,
    message: String,
) -> Result<Acquired<ParsedModels>, SourceFailure> {
    let source = SourceKind::ModelsEndpoint;
    match cached_payload(storage, source) {
        Some((payload, fetched_at)) => match parse_models_endpoint(&payload) {
            Ok(parsed) => Ok(Acquired {
                health: stale(source, fetched_at.clone(), parsed.models.len(), &message),
                warnings: vec![format!(
                    "Models API unavailable ({message}); using cached data from {fetched_at}."
                )],
                data: parsed,
                used_cache: true,
            }),
            Err(error) => Err(failure(
                source,
                format!("{message}; cached models are also invalid: {error}"),
            )),
        },
        None => Err(failure(source, message)),
    }
}

fn fallback_console(
    storage: &Storage,
    message: String,
) -> Result<Acquired<ConsoleIntel>, SourceFailure> {
    let source = SourceKind::ConsolePage;
    match cached_payload(storage, source) {
        Some((payload, fetched_at)) => match parse_console_page(&payload) {
            Ok(mut intel) => {
                intel.observed_at = fetched_at.clone();
                let count = intel.rows.len();
                Ok(Acquired {
                    health: stale(source, fetched_at.clone(), count, &message),
                    warnings: vec![format!(
                        "Console limits unavailable ({message}); using cached data from {fetched_at}."
                    )],
                    data: intel,
                    used_cache: true,
                })
            }
            Err(error) => Err(failure(
                source,
                format!("{message}; cached Console data is also invalid: {error}"),
            )),
        },
        None => Err(failure(source, message)),
    }
}

fn fallback_docs(storage: &Storage, message: String) -> Result<Acquired<DocsIntel>, SourceFailure> {
    let source = SourceKind::Docs;
    match cached_payload(storage, source) {
        Some((payload, fetched_at)) => match parse_docs(&payload) {
            Ok(mut intel) => {
                intel.observed_at = fetched_at.clone();
                let count = intel.statements.len();
                Ok(Acquired {
                    health: stale(source, fetched_at.clone(), count, &message),
                    warnings: vec![format!(
                        "Go documentation unavailable ({message}); using cached data from {fetched_at}."
                    )],
                    data: intel,
                    used_cache: true,
                })
            }
            Err(error) => Err(failure(
                source,
                format!("{message}; cached documentation is also invalid: {error}"),
            )),
        },
        None => Err(failure(source, message)),
    }
}

fn cached_payload(storage: &Storage, source: SourceKind) -> Option<(String, String)> {
    storage
        .load_source(source.key())
        .ok()
        .flatten()
        .map(|cached| (cached.payload, cached.fetched_at))
}

fn healthy(source: SourceKind, observed_at: String, item_count: usize) -> SourceHealth {
    SourceHealth {
        source,
        label: source.label().into(),
        url: source.url().into(),
        status: SourceStatus::Healthy,
        last_success_at: Some(observed_at),
        age_seconds: Some(0),
        item_count: Some(item_count),
        message: None,
    }
}

fn stale(
    source: SourceKind,
    last_success_at: String,
    item_count: usize,
    message: &str,
) -> SourceHealth {
    SourceHealth {
        source,
        label: source.label().into(),
        url: source.url().into(),
        status: SourceStatus::Stale,
        age_seconds: age_seconds(&last_success_at),
        last_success_at: Some(last_success_at),
        item_count: Some(item_count),
        message: Some(message.to_string()),
    }
}

fn failure(source: SourceKind, message: String) -> SourceFailure {
    SourceFailure {
        health: SourceHealth {
            source,
            label: source.label().into(),
            url: source.url().into(),
            status: SourceStatus::Error,
            last_success_at: None,
            age_seconds: None,
            item_count: None,
            message: Some(message.clone()),
        },
        message,
    }
}

fn fetch_message(error: &FetchError) -> String {
    match error {
        FetchError::Network { attempts, message } => {
            format!("network error after {attempts} attempts ({message})")
        }
        FetchError::Http { status, message } => format!("HTTP {status} ({message})"),
        FetchError::TooLarge => "response exceeded the size limit".into(),
        FetchError::Body(message) => format!("response body error: {message}"),
    }
}

pub fn age_seconds(timestamp: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(timestamp).ok().map(|value| {
        (Utc::now() - value.with_timezone(&Utc))
            .num_seconds()
            .max(0)
    })
}

pub fn merge_health(previous: &[SourceHealth], current: Vec<SourceHealth>) -> Vec<SourceHealth> {
    SourceKind::ALL
        .into_iter()
        .filter_map(|source| {
            current
                .iter()
                .find(|health| health.source == source)
                .cloned()
                .or_else(|| {
                    previous
                        .iter()
                        .find(|health| health.source == source)
                        .cloned()
                })
        })
        .collect()
}
