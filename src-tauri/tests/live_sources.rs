use openfinite_lib::classifier::{classify_model, merge_model, ClassificationInput, SourceTimes};
use openfinite_lib::models::settings::AppSettings;
use openfinite_lib::models::{AvailabilityStatus, SourceKind, UsageStatus};
use openfinite_lib::parser::{parse_console_page, parse_docs, parse_models_endpoint};
use openfinite_lib::services::http::HttpClient;
use openfinite_lib::services::sync::SyncManager;
use openfinite_lib::storage::Storage;
use std::sync::Arc;
use tempfile::tempdir;

/// Opt-in smoke test against the real public sources:
/// `cargo test --test live_sources -- --ignored --nocapture`
#[tokio::test]
#[ignore]
async fn live_sources_still_parse_and_classify() {
    let http = HttpClient::new().unwrap();

    let models_payload = http
        .fetch_text(SourceKind::ModelsEndpoint.url())
        .await
        .unwrap();
    let models = parse_models_endpoint(&models_payload.body).unwrap();

    let console_payload = http
        .fetch_text(SourceKind::ConsolePage.url())
        .await
        .unwrap();
    let console = parse_console_page(&console_payload.body).unwrap();

    let docs_payload = http.fetch_text(SourceKind::Docs.url()).await.unwrap();
    let docs = parse_docs(&docs_payload.body).unwrap();

    let observed = models.observed_at.clone();
    let mut unlimited = 0;
    let mut free = 0;
    let mut limited = 0;
    let mut unknown = 0;
    let mut regions = 0;
    for raw in &models.models {
        let classification = classify_model(&ClassificationInput {
            model: raw,
            console_row: console.rows.get(&raw.id),
            console: Some(&console),
            docs: Some(&docs),
            source_times: SourceTimes {
                models: &observed,
                console: Some(&console.observed_at),
                docs: Some(&docs.observed_at),
            },
        });
        match classification.usage.status {
            UsageStatus::Unlimited => unlimited += 1,
            UsageStatus::Limited => limited += 1,
            UsageStatus::Unknown => unknown += 1,
        }
        if classification.pricing.status == openfinite_lib::models::PricingStatus::Free {
            free += 1;
        }
        if classification.availability.status == AvailabilityStatus::RegionRestricted {
            regions += 1;
        }
        let _ = merge_model(raw, classification, &observed);
    }

    println!(
        "live models={} console_rows={} docs_statements={} free={} unlimited={} limited={} unknown={} region_restricted={}",
        models.models.len(),
        console.rows.len(),
        docs.statements.len(),
        free,
        unlimited,
        limited,
        unknown,
        regions
    );

    assert!(!models.models.is_empty());
    assert!(!console.rows.is_empty());
    assert!(console.free_models_daily_limit);
}

/// End-to-end opt-in sync against the real sources and a temporary local store.
#[tokio::test]
#[ignore]
async fn live_sync_persists_a_complete_snapshot() {
    let dir = tempdir().unwrap();
    let storage = Arc::new(Storage::open(dir.path().join("openfinite.redb")).unwrap());
    let http = HttpClient::new().unwrap();
    let manager = SyncManager::new(storage.clone(), http, AppSettings::default()).unwrap();

    let report = manager.sync(None).await.unwrap();
    assert!(report.model_count > 0);

    let snapshot = storage.load_latest_snapshot().unwrap().unwrap();
    assert_eq!(snapshot.models.len(), report.model_count);
    assert_eq!(snapshot.summary.total_models, report.model_count);
    assert!(storage.load_source("models_endpoint").unwrap().is_some());
    assert!(storage.load_source("console_page").unwrap().is_some());
    assert!(storage.load_source("docs").unwrap().is_some());

    println!(
        "live sync persisted {} models, {} changes, warnings={:?}",
        report.model_count, report.changes_detected, report.warnings
    );
}
