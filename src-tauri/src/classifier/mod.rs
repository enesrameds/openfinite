use crate::models::{
    AvailabilityInfo, AvailabilityStatus, CampaignInfo, CampaignStatus, ModelRecord, PricingInfo,
    PricingStatus, SourceEvidence, SourceKind, UsageInfo, UsageStatus,
};
use crate::parser::{normalize_model_name, ConsoleIntel, ConsoleRow, DocsIntel, RawModel};

#[derive(Debug, Clone, Copy)]
pub struct SourceTimes<'a> {
    pub models: &'a str,
    pub console: Option<&'a str>,
    pub docs: Option<&'a str>,
}

pub struct ClassificationInput<'a> {
    pub model: &'a RawModel,
    pub console_row: Option<&'a ConsoleRow>,
    pub console: Option<&'a ConsoleIntel>,
    pub docs: Option<&'a DocsIntel>,
    pub source_times: SourceTimes<'a>,
}

#[derive(Debug, Clone)]
pub struct Classification {
    pub pricing: PricingInfo,
    pub usage: UsageInfo,
    pub availability: AvailabilityInfo,
    pub campaign: CampaignInfo,
    pub sources: Vec<SourceEvidence>,
}

/// Provider-specific classification is isolated behind this trait so another
/// provider can be added without touching the dashboard.
pub trait ModelClassifier {
    fn id(&self) -> &'static str;
    fn classify(&self, input: &ClassificationInput<'_>) -> Classification;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct OpenCodeGoClassifier;

pub fn classify_model(input: &ClassificationInput<'_>) -> Classification {
    OpenCodeGoClassifier.classify(input)
}

impl ModelClassifier for OpenCodeGoClassifier {
    fn id(&self) -> &'static str {
        "opencode-go"
    }

    fn classify(&self, input: &ClassificationInput<'_>) -> Classification {
        let docs_statements = input
            .docs
            .and_then(|docs| {
                docs.statements
                    .get(&normalize_model_name(&input.model.name))
            })
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        let pricing = classify_pricing(input);
        let campaign = classify_campaign(input, docs_statements);
        let availability = classify_availability(input, docs_statements, &campaign);
        let usage = classify_usage(input, docs_statements);

        let mut sources = Vec::new();
        sources.push(SourceEvidence {
            source: SourceKind::ModelsEndpoint,
            url: SourceKind::ModelsEndpoint.url().to_string(),
            field: "catalog, pricing, go metadata".into(),
            observed_at: input.source_times.models.to_string(),
            detail: format!(
                "Catalog entry `{}` from the public Go models endpoint.",
                input.model.id
            ),
        });
        if let (Some(row), Some(observed_at)) = (input.console_row, input.source_times.console) {
            sources.push(SourceEvidence {
                source: SourceKind::ConsolePage,
                url: SourceKind::ConsolePage.url().to_string(),
                field: "usage limits, campaign, regions".into(),
                observed_at: observed_at.to_string(),
                detail: format!(
                    "Console row `{}` ({} notes).",
                    row.id,
                    if row.notes.is_empty() {
                        "no".to_string()
                    } else {
                        row.notes.join(", ")
                    }
                ),
            });
        }
        if let (Some(_docs), Some(observed_at)) = (input.docs, input.source_times.docs) {
            if !docs_statements.is_empty() {
                sources.push(SourceEvidence {
                    source: SourceKind::Docs,
                    url: SourceKind::Docs.url().to_string(),
                    field: "free and campaign statements".into(),
                    observed_at: observed_at.to_string(),
                    detail: docs_statements.join(" "),
                });
            }
        }

        Classification {
            pricing,
            usage,
            availability,
            campaign,
            sources,
        }
    }
}

fn classify_pricing(input: &ClassificationInput<'_>) -> PricingInfo {
    let input_price = input.model.input_price.filter(|value| *value >= 0.0);
    let output_price = input.model.output_price.filter(|value| *value >= 0.0);

    let (status, reason) = match (input_price, output_price) {
        (Some(input), Some(output)) if input == 0.0 && output == 0.0 => (
            PricingStatus::Free,
            "Input and output token prices are both $0 per 1M tokens.".to_string(),
        ),
        (Some(input), Some(output)) => (
            PricingStatus::Paid,
            format!("Listed at ${input:.4} input / ${output:.4} output per 1M tokens."),
        ),
        (Some(input), _) if input > 0.0 => (
            PricingStatus::Paid,
            format!("Input pricing is ${input:.4} per 1M tokens; output price is missing."),
        ),
        (_, Some(output)) if output > 0.0 => (
            PricingStatus::Paid,
            format!("Output pricing is ${output:.4} per 1M tokens; input price is missing."),
        ),
        _ => (
            PricingStatus::Unknown,
            "Token pricing is missing or incomplete in the source data.".to_string(),
        ),
    };

    PricingInfo {
        status,
        input_per_million: input_price,
        output_per_million: output_price,
        cache_read_per_million: input.model.cache_read_price,
        cache_write_per_million: input.model.cache_write_price,
        has_multipliers: input.model.has_multipliers,
        currency: "USD".into(),
        reason,
        observed_at: input.source_times.models.to_string(),
    }
}

fn classify_usage(input: &ClassificationInput<'_>, docs_statements: &[String]) -> UsageInfo {
    let go = input.model.go.as_ref();
    let go_monthly = go
        .and_then(|go| go.monthly_usage.as_ref())
        .and_then(|values| values.go);
    let go_plus_monthly = go
        .and_then(|go| go.monthly_usage.as_ref())
        .and_then(|values| values.go_plus);
    let go_teams_monthly = go
        .and_then(|go| go.monthly_usage.as_ref())
        .and_then(|values| values.go_teams);

    let console_go_monthly = input.console_row.and_then(|row| row.go_monthly.numeric());
    let console_go_plus_monthly = input
        .console_row
        .and_then(|row| row.go_plus_monthly.numeric());
    let console_unlimited = input
        .console_row
        .is_some_and(|row| row.go_monthly.is_unlimited() || row.go_plus_monthly.is_unlimited());
    let docs_unlimited = docs_statements.iter().any(|statement| {
        let lower = statement.to_lowercase();
        lower.contains("unlimited") || lower.contains("no usage limit")
    });
    let docs_daily_limit = docs_statements
        .iter()
        .any(|statement| statement.to_lowercase().contains("daily request limit"));
    let free_daily_limit = input
        .console
        .is_some_and(|console| console.free_models_daily_limit)
        || input.docs.is_some_and(|docs| docs.free_models_daily_limit)
        || docs_daily_limit;

    let has_numeric_limit = go_monthly.is_some()
        || go_plus_monthly.is_some()
        || go_teams_monthly.is_some()
        || console_go_monthly.is_some()
        || console_go_plus_monthly.is_some();

    let unlimited_evidence = console_unlimited || docs_unlimited;
    let pricing_free =
        input.model.input_price == Some(0.0) && input.model.output_price == Some(0.0);

    let mut caveat = None;
    let (status, scope, reason) = if unlimited_evidence && has_numeric_limit {
        (
            UsageStatus::Unknown,
            "conflicting_sources",
            "Sources disagree: an unlimited marker appears alongside a numeric allowance, so no unlimited claim is made."
                .to_string(),
        )
    } else if unlimited_evidence {
        if pricing_free && free_daily_limit {
            caveat = Some(
                "The Console FAQ says free models still have a daily request limit; ∞ describes the Go monthly allowance."
                    .to_string(),
            );
        }
        (
            UsageStatus::Unlimited,
            "go_monthly_allowance",
            "The Console limits table explicitly shows ∞ for the Go monthly allowance.".to_string(),
        )
    } else if has_numeric_limit {
        (
            UsageStatus::Limited,
            "go_monthly_allowance",
            format!(
                "Go monthly allowance{}.",
                format_plan_allowances(go_monthly, go_plus_monthly, go_teams_monthly)
            ),
        )
    } else if pricing_free && free_daily_limit {
        (
            UsageStatus::Limited,
            "free_daily_requests",
            "The Console FAQ states that free models have a daily request limit.".to_string(),
        )
    } else {
        (
            UsageStatus::Unknown,
            "unknown",
            "No usage-limit information was present in the available sources.".to_string(),
        )
    };

    let estimated_requests_5h = input
        .console_row
        .map(|row| crate::models::PlanValues {
            go: row.go_requests.numeric().map(|value| value as u64),
            go_plus: row.go_plus_requests.numeric().map(|value| value as u64),
            go_teams: None,
        })
        .unwrap_or_default();

    UsageInfo {
        status,
        scope: scope.into(),
        go_monthly_usd: go_monthly,
        go_plus_monthly_usd: go_plus_monthly,
        go_teams_monthly_usd: go_teams_monthly,
        console_go_monthly_usd: console_go_monthly,
        console_go_plus_monthly_usd: console_go_plus_monthly,
        estimated_requests_5h,
        reason,
        caveat,
        observed_at: input.source_times.models.to_string(),
    }
}

fn format_plan_allowances(go: Option<f64>, go_plus: Option<f64>, go_teams: Option<f64>) -> String {
    let mut parts = Vec::new();
    if let Some(value) = go {
        parts.push(format!("Go ${value:.0}"));
    }
    if let Some(value) = go_plus {
        parts.push(format!("Go Plus ${value:.0}"));
    }
    if let Some(value) = go_teams {
        parts.push(format!("Go Teams ${value:.0}"));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(": {}", parts.join(", "))
    }
}

fn classify_availability(
    input: &ClassificationInput<'_>,
    docs_statements: &[String],
    campaign: &CampaignInfo,
) -> AvailabilityInfo {
    let mut notes = Vec::new();
    let mut limited_regions = input.model.go.as_ref().and_then(|go| go.limited_regions);
    if input
        .console_row
        .is_some_and(|row| row.has_note("limitedregions"))
    {
        limited_regions = Some(true);
        notes.push("Console marks this model as limited to certain regions.".into());
    }
    let docs_region = docs_statements.iter().any(|statement| {
        let lower = statement.to_lowercase();
        (lower.contains("region") || lower.contains("countries"))
            && (lower.contains("limited")
                || lower.contains("not available")
                || lower.contains("refused"))
    });
    if docs_region {
        limited_regions = Some(true);
        notes.push("The Go documentation notes regional restrictions.".into());
    }
    if limited_regions == Some(true) && notes.is_empty() {
        notes.push("The models endpoint reports limited regional availability.".into());
    }

    let (status, reason) = if limited_regions == Some(true) {
        (
            AvailabilityStatus::RegionRestricted,
            "Regional restrictions are reported by at least one source.".to_string(),
        )
    } else if campaign.status == CampaignStatus::LimitedTime {
        (
            AvailabilityStatus::Temporary,
            "A limited-time campaign is active for this model.".to_string(),
        )
    } else if input.model.go.is_some() {
        (
            AvailabilityStatus::Available,
            "The model is present in the public Go catalog without a regional or temporary note."
                .to_string(),
        )
    } else {
        (
            AvailabilityStatus::Unknown,
            "Go availability metadata is missing from the source.".to_string(),
        )
    };

    AvailabilityInfo {
        status,
        limited_regions,
        reason,
        notes,
    }
}

fn classify_campaign(input: &ClassificationInput<'_>, docs_statements: &[String]) -> CampaignInfo {
    let mut evidence = Vec::new();
    let mut limited_time = false;
    let mut permanent = false;

    if input
        .console_row
        .is_some_and(|row| row.has_note("limitedtime"))
    {
        limited_time = true;
        evidence.push("Console marks the offer as limited time.".into());
    }
    for statement in docs_statements {
        let lower = statement.to_lowercase();
        if lower.contains("limited time") || lower.contains("temporar") {
            limited_time = true;
            evidence.push(format!("Go documentation: {statement}"));
        }
        if lower.contains("permanent") || lower.contains("always free") {
            permanent = true;
            evidence.push(format!("Go documentation: {statement}"));
        }
    }

    let (status, reason) = if limited_time {
        (
            CampaignStatus::LimitedTime,
            "A source explicitly marks this offer or usage as limited time.".to_string(),
        )
    } else if permanent {
        (
            CampaignStatus::Permanent,
            "A source explicitly describes the offer as permanent.".to_string(),
        )
    } else {
        (
            CampaignStatus::Unknown,
            "No campaign information is published; the offer is not assumed permanent.".to_string(),
        )
    };

    CampaignInfo {
        status,
        reason,
        evidence,
    }
}

/// Combine a raw catalog entry with its classification and source-independent metadata.
pub fn merge_model(
    raw: &RawModel,
    classification: Classification,
    observed_at: &str,
) -> ModelRecord {
    let upstream_provider = raw.canonical_id.as_ref().and_then(|canonical| {
        canonical
            .split('/')
            .next()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
    });

    ModelRecord {
        id: raw.id.clone(),
        name: raw.name.clone(),
        provider: raw.owned_by.clone().unwrap_or_else(|| "Unknown".into()),
        upstream_provider,
        canonical_id: raw.canonical_id.clone(),
        model_type: raw.model_type.clone(),
        description: raw.description.clone(),
        family: raw.family.clone(),
        created_at: raw.created_at,
        release_date: raw.release_date.clone(),
        last_updated: raw.last_updated.clone(),
        knowledge: raw.knowledge.clone(),
        open_weights: raw.open_weights,
        context_limit: raw.context_limit,
        input_limit: raw.input_limit,
        output_limit: raw.output_limit,
        pricing: classification.pricing,
        usage: classification.usage,
        availability: classification.availability,
        campaign: classification.campaign,
        training_on_data: raw.go.as_ref().and_then(|go| go.training),
        zero_data_retention: raw.go.as_ref().and_then(|go| go.zdr),
        featured: raw.go.as_ref().is_some_and(|go| go.featured),
        modalities: raw.modalities.clone(),
        capabilities: raw.capabilities.clone(),
        recommended_api: raw.recommended_api.clone(),
        raw_status: raw.raw_status.clone(),
        verified_at: observed_at.to_string(),
        sources: classification.sources,
    }
}
