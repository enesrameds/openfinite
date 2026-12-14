use openfinite_lib::classifier::{classify_model, merge_model, ClassificationInput, SourceTimes};
use openfinite_lib::models::{ChangeKind, ModelRecord, UsageStatus};
use openfinite_lib::parser::{parse_console_page, parse_docs, parse_models_endpoint};
use openfinite_lib::services::change_detection::detect_changes;

const OBSERVED: &str = "2026-12-13T10:00:00Z";

fn records() -> Vec<ModelRecord> {
    let models = parse_models_endpoint(include_str!("fixtures/models.json")).unwrap();
    let console = parse_console_page(include_str!("fixtures/console-go.html")).unwrap();
    let docs = parse_docs(include_str!("fixtures/go-docs.md")).unwrap();
    models
        .models
        .iter()
        .map(|raw| {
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
        })
        .collect()
}

#[test]
fn detects_unlimited_pricing_region_and_catalog_changes() {
    let previous = records();
    let mut current = previous.clone();

    current
        .iter_mut()
        .find(|model| model.id == "subq-savant-1.4-free")
        .unwrap()
        .usage
        .status = UsageStatus::Limited;
    current
        .iter_mut()
        .find(|model| model.id == "kimi-k3")
        .unwrap()
        .usage
        .status = UsageStatus::Unlimited;
    let muse = current
        .iter_mut()
        .find(|model| model.id == "muse-ember-1.1-free")
        .unwrap();
    muse.pricing.status = openfinite_lib::models::PricingStatus::Paid;
    muse.pricing.input_per_million = Some(1.0);
    let step = current
        .iter_mut()
        .find(|model| model.id == "step-5")
        .unwrap();
    step.availability.limited_regions = Some(true);
    step.availability.status = openfinite_lib::models::AvailabilityStatus::RegionRestricted;

    current.retain(|model| model.id != "muse-spark-1.3-contributor");
    let mut added = previous
        .iter()
        .find(|model| model.id == "kimi-k3")
        .unwrap()
        .clone();
    added.id = "brand-new-model".into();
    added.name = "Brand New Model".into();
    current.push(added);

    let changes = detect_changes(&previous, &current, OBSERVED);
    let kinds: Vec<ChangeKind> = changes.iter().map(|change| change.kind).collect();

    assert!(kinds.contains(&ChangeKind::UnlimitedLost));
    assert!(kinds.contains(&ChangeKind::UnlimitedGained));
    assert!(kinds.contains(&ChangeKind::PricingChanged));
    assert!(kinds.contains(&ChangeKind::RegionChanged));
    assert!(kinds.contains(&ChangeKind::ModelAdded));
    assert!(kinds.contains(&ChangeKind::ModelRemoved));
    assert!(changes
        .iter()
        .all(|change| change.detected_at == OBSERVED && change.id == 0));
}

#[test]
fn identical_snapshots_produce_no_changes() {
    let previous = records();
    let changes = detect_changes(&previous, &previous, OBSERVED);
    assert!(changes.is_empty());
}
