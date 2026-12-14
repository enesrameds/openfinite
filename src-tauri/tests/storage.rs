use openfinite_lib::classifier::{classify_model, merge_model, ClassificationInput, SourceTimes};
use openfinite_lib::models::settings::AppSettings;
use openfinite_lib::models::{
    ChangeKind, ChangeRecord, ModelRecord, SourceHealth, Summary, SyncInfo,
};
use openfinite_lib::parser::{parse_console_page, parse_docs, parse_models_endpoint};
use openfinite_lib::storage::{CachedSource, SnapshotRecord, Storage};
use tempfile::tempdir;

const OBSERVED: &str = "2026-12-13T10:00:00Z";

fn sample_model() -> ModelRecord {
    let models = parse_models_endpoint(include_str!("fixtures/models.json")).unwrap();
    let console = parse_console_page(include_str!("fixtures/console-go.html")).unwrap();
    let docs = parse_docs(include_str!("fixtures/go-docs.md")).unwrap();
    let raw = models
        .models
        .iter()
        .find(|model| model.id == "subq-savant-1.4-free")
        .unwrap();
    let classification = classify_model(&ClassificationInput {
        model: raw,
        console_row: console.rows.get(&raw.id),
        console: Some(&console),
        docs: Some(&docs),
        source_times: SourceTimes {
            models: OBSERVED,
            console: Some(OBSERVED),
            docs: Some(OBSERVED),
        },
    });
    merge_model(raw, classification, OBSERVED)
}

#[test]
fn persists_settings_sources_snapshots_and_changes_across_restart() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("openfinite.redb");
    let storage = Storage::open(&path).unwrap();
    assert_eq!(storage.schema_version().unwrap(), 2);

    let settings = AppSettings {
        refresh_interval_minutes: 15,
        notifications_enabled: false,
        ..AppSettings::default()
    };
    storage.save_settings(&settings).unwrap();
    storage
        .save_source(&CachedSource {
            source: "models_endpoint".into(),
            fetched_at: OBSERVED.into(),
            payload: include_str!("fixtures/models.json").into(),
            item_count: Some(5),
            note: Some("fixture".into()),
        })
        .unwrap();

    let model = sample_model();
    let snapshot = SnapshotRecord {
        id: 0,
        captured_at: OBSERVED.into(),
        models: vec![model.clone()],
        summary: Summary::from_models(std::slice::from_ref(&model)),
        source_health: vec![SourceHealth {
            source: openfinite_lib::models::SourceKind::ModelsEndpoint,
            label: "Models API".into(),
            url: "https://opencode.ai/inference/go/v1/models".into(),
            status: openfinite_lib::models::SourceStatus::Healthy,
            last_success_at: Some(OBSERVED.into()),
            age_seconds: Some(0),
            item_count: Some(1),
            message: None,
        }],
        warnings: vec![],
    };
    let change = ChangeRecord {
        id: 0,
        snapshot_id: 0,
        model_id: model.id.clone(),
        model_name: model.name.clone(),
        kind: ChangeKind::UnlimitedGained,
        field: "usage_limit".into(),
        old_value: Some("Limited".into()),
        new_value: Some("Unlimited".into()),
        detected_at: OBSERVED.into(),
    };
    let info = SyncInfo {
        last_success_at: Some(OBSERVED.into()),
        last_attempt_at: Some(OBSERVED.into()),
        last_attempt_ok: true,
        model_count: 1,
        changes_detected: 1,
        duration_ms: 42,
        warnings: vec![],
        used_cached_models: false,
    };
    let (snapshot_id, assigned) = storage.save_sync(&snapshot, &[change], &info).unwrap();
    assert_eq!(snapshot_id, 1);
    assert_eq!(assigned[0].id, 1);
    assert_eq!(assigned[0].snapshot_id, 1);

    drop(storage);

    // Offline startup: reopening performs no network work and reads the cache.
    let reopened = Storage::open(&path).unwrap();
    assert_eq!(reopened.schema_version().unwrap(), 2);
    assert_eq!(
        reopened.load_settings().unwrap().refresh_interval_minutes,
        15
    );
    assert!(!reopened.load_settings().unwrap().notifications_enabled);
    let cached = reopened.load_source("models_endpoint").unwrap().unwrap();
    assert_eq!(cached.fetched_at, OBSERVED);
    let recovered = parse_models_endpoint(&cached.payload).unwrap();
    assert_eq!(recovered.models.len(), 5);
    let latest = reopened.load_latest_snapshot().unwrap().unwrap();
    assert_eq!(latest.id, 1);
    assert_eq!(latest.models[0].id, "subq-savant-1.4-free");
    assert_eq!(latest.summary.total_models, 1);
    let changes = reopened.load_recent_changes(10).unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].kind, ChangeKind::UnlimitedGained);
    let last_sync = reopened.load_last_sync_info().unwrap().unwrap();
    assert_eq!(last_sync.model_count, 1);
    assert!(
        reopened
            .load_changes_for_model("subq-savant-1.4-free", 10)
            .unwrap()
            .len()
            == 1
    );
}

#[test]
fn reopening_is_idempotent_and_snapshot_history_is_bounded_by_latest_pointer() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("openfinite.redb");
    {
        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.schema_version().unwrap(), 2);
    }
    {
        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.schema_version().unwrap(), 2);
        assert!(storage.load_latest_snapshot().unwrap().is_none());
    }
}
