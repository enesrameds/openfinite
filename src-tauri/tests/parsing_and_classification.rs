use openfinite_lib::classifier::{classify_model, merge_model, ClassificationInput, SourceTimes};
use openfinite_lib::models::{AvailabilityStatus, CampaignStatus, PricingStatus, UsageStatus};
use openfinite_lib::parser::{
    normalize_model_name, parse_console_page, parse_docs, parse_models_endpoint, ConsoleIntel,
    DocsIntel, ParsedModels, RawModel,
};

const OBSERVED: &str = "2026-12-13T10:00:00Z";

fn parsed_models() -> ParsedModels {
    parse_models_endpoint(include_str!("fixtures/models.json")).expect("models fixture parses")
}

fn console() -> ConsoleIntel {
    parse_console_page(include_str!("fixtures/console-go.html")).expect("console fixture parses")
}

fn docs() -> DocsIntel {
    parse_docs(include_str!("fixtures/go-docs.md")).expect("docs fixture parses")
}

fn raw<'a>(models: &'a ParsedModels, id: &str) -> &'a RawModel {
    models
        .models
        .iter()
        .find(|model| model.id == id)
        .unwrap_or_else(|| panic!("missing fixture model {id}"))
}

fn classify(
    model: &RawModel,
    console: &ConsoleIntel,
    docs: &DocsIntel,
) -> openfinite_lib::classifier::Classification {
    let row = console.rows.get(&model.id);
    classify_model(&ClassificationInput {
        model,
        console_row: row,
        console: Some(console),
        docs: Some(docs),
        source_times: SourceTimes {
            models: OBSERVED,
            console: Some(OBSERVED),
            docs: Some(OBSERVED),
        },
    })
}

#[test]
fn parses_real_models_response_and_core_fields() {
    let models = parsed_models();
    assert_eq!(models.models.len(), 5);
    let subq = raw(&models, "subq-savant-1.4-free");
    assert_eq!(subq.name, "SubQ Savant 1.4 Free");
    assert_eq!(subq.input_price, Some(0.0));
    assert_eq!(subq.output_price, Some(0.0));
    assert_eq!(subq.go.as_ref().unwrap().limited_regions, Some(true));
    assert!(subq.go.as_ref().unwrap().monthly_usage.is_none());
}

#[test]
fn missing_fields_are_kept_unknown_instead_of_invented() {
    let payload = r#"{"object":"list","data":[{"id":"bare-model","object":"model"}]}"#;
    let parsed = parse_models_endpoint(payload).expect("minimal model is valid");
    let model = &parsed.models[0];
    assert_eq!(model.id, "bare-model");
    assert_eq!(model.name, "bare-model");
    assert_eq!(model.input_price, None);
    assert_eq!(model.output_price, None);
    assert!(model.go.is_none());

    let classification = classify_model(&ClassificationInput {
        model,
        console_row: None,
        console: None,
        docs: None,
        source_times: SourceTimes {
            models: OBSERVED,
            console: None,
            docs: None,
        },
    });
    assert_eq!(classification.pricing.status, PricingStatus::Unknown);
    assert_eq!(classification.usage.status, UsageStatus::Unknown);
    assert_eq!(
        classification.availability.status,
        AvailabilityStatus::Unknown
    );
}

#[test]
fn invalid_and_empty_model_payloads_are_rejected() {
    assert!(parse_models_endpoint("not json").is_err());
    assert!(parse_models_endpoint(r#"{"data":{}}"#).is_err());
    assert!(parse_models_endpoint(r#"{"object":"list","data":[]}"#).is_err());
    assert!(parse_models_endpoint(r#"{"object":"list","data":[{"object":"model"}]}"#).is_err());
}

#[test]
fn console_parser_reads_infinity_notes_and_daily_limit_fact() {
    let console = console();
    assert_eq!(console.rows.len(), 4);
    assert!(console.free_models_daily_limit);
    let subq = &console.rows["subq-savant-1.4-free"];
    assert!(subq.go_monthly.is_unlimited());
    assert!(subq.go_plus_monthly.is_unlimited());
    assert!(subq.has_note("limitedtime"));
    assert!(console.rows["muse-spark-1.3-contributor"].has_note("limitedregions"));
    assert!(console.rows["step-5"].has_note("limitedtime"));
}

#[test]
fn docs_parser_maps_statements_by_normalized_name() {
    let docs = docs();
    let key = normalize_model_name("SubQ Savant 1.4 Free");
    let statements = docs.statements.get(&key).expect("SubQ statement exists");
    assert!(statements
        .iter()
        .any(|statement| statement.to_lowercase().contains("limited time")));
}

#[test]
fn free_price_does_not_imply_unlimited() {
    let models = parsed_models();
    let console = console();
    let docs = docs();
    let classification = classify(raw(&models, "muse-ember-1.1-free"), &console, &docs);
    assert_eq!(classification.pricing.status, PricingStatus::Free);
    assert_eq!(classification.usage.status, UsageStatus::Limited);
    assert_eq!(classification.campaign.status, CampaignStatus::LimitedTime);
}

#[test]
fn explicit_console_infinity_is_the_only_unlimited_evidence() {
    let models = parsed_models();
    let console = console();
    let docs = docs();
    let classification = classify(raw(&models, "subq-savant-1.4-free"), &console, &docs);
    assert_eq!(classification.usage.status, UsageStatus::Unlimited);
    assert!(classification.usage.caveat.is_some());
    assert_eq!(
        classification.availability.status,
        AvailabilityStatus::RegionRestricted
    );
}

#[test]
fn conflicting_unlimited_and_numeric_evidence_stays_unknown() {
    let models = parsed_models();
    let console = console();
    let docs = docs();
    let mut model = raw(&models, "subq-savant-1.4-free").clone();
    model.go.as_mut().unwrap().monthly_usage = Some(openfinite_lib::models::PlanValues {
        go: Some(15.0),
        go_plus: Some(60.0),
        go_teams: Some(20.0),
    });
    let classification = classify(&model, &console, &docs);
    assert_eq!(classification.usage.status, UsageStatus::Unknown);
    assert!(classification.usage.reason.contains("disagree"));
}

#[test]
fn region_and_temporary_status_are_independent_from_pricing() {
    let models = parsed_models();
    let console = console();
    let docs = docs();

    let muse_spark = classify(raw(&models, "muse-spark-1.3-contributor"), &console, &docs);
    assert_eq!(
        muse_spark.availability.status,
        AvailabilityStatus::RegionRestricted
    );
    assert_eq!(muse_spark.availability.limited_regions, Some(true));

    let step = classify(raw(&models, "step-5"), &console, &docs);
    assert_eq!(step.campaign.status, CampaignStatus::LimitedTime);
    assert_eq!(step.availability.status, AvailabilityStatus::Temporary);
    assert_eq!(step.usage.status, UsageStatus::Limited);
}

#[test]
fn merged_record_keeps_metadata_and_source_evidence() {
    let models = parsed_models();
    let console = console();
    let docs = docs();
    let raw = raw(&models, "subq-savant-1.4-free");
    let classification = classify(raw, &console, &docs);
    let record = merge_model(raw, classification, OBSERVED);
    assert_eq!(record.id, "subq-savant-1.4-free");
    assert_eq!(record.provider, "opencode");
    assert_eq!(record.upstream_provider.as_deref(), Some("subquadratic"));
    assert!(record.sources.len() >= 3);
    assert_eq!(record.verified_at, OBSERVED);
}
