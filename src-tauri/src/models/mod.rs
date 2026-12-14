use serde::{Deserialize, Serialize};

pub mod settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    ModelsEndpoint,
    ConsolePage,
    Docs,
}

impl SourceKind {
    pub const ALL: [SourceKind; 3] = [
        SourceKind::ModelsEndpoint,
        SourceKind::ConsolePage,
        SourceKind::Docs,
    ];

    pub fn key(self) -> &'static str {
        match self {
            SourceKind::ModelsEndpoint => "models_endpoint",
            SourceKind::ConsolePage => "console_page",
            SourceKind::Docs => "docs",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SourceKind::ModelsEndpoint => "Models API",
            SourceKind::ConsolePage => "Console limits",
            SourceKind::Docs => "Go documentation",
        }
    }

    pub fn url(self) -> &'static str {
        match self {
            SourceKind::ModelsEndpoint => "https://opencode.ai/inference/go/v1/models",
            SourceKind::ConsolePage => "https://opencode.ai/console/go",
            SourceKind::Docs => "https://opencode.ai/docs/console/go.md",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceStatus {
    Healthy,
    Stale,
    Error,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceHealth {
    pub source: SourceKind,
    pub label: String,
    pub url: String,
    pub status: SourceStatus,
    pub last_success_at: Option<String>,
    pub age_seconds: Option<i64>,
    pub item_count: Option<usize>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PricingStatus {
    Free,
    Paid,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingInfo {
    pub status: PricingStatus,
    pub input_per_million: Option<f64>,
    pub output_per_million: Option<f64>,
    pub cache_read_per_million: Option<f64>,
    pub cache_write_per_million: Option<f64>,
    pub has_multipliers: bool,
    pub currency: String,
    pub reason: String,
    pub observed_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageStatus {
    Unlimited,
    Limited,
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PlanValues<T> {
    pub go: Option<T>,
    pub go_plus: Option<T>,
    pub go_teams: Option<T>,
}

impl<T> PlanValues<T> {
    pub fn any(&self) -> bool {
        self.go.is_some() || self.go_plus.is_some() || self.go_teams.is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageInfo {
    pub status: UsageStatus,
    /// The scope of the classification, such as `go_monthly_allowance`.
    pub scope: String,
    pub go_monthly_usd: Option<f64>,
    pub go_plus_monthly_usd: Option<f64>,
    pub go_teams_monthly_usd: Option<f64>,
    pub console_go_monthly_usd: Option<f64>,
    pub console_go_plus_monthly_usd: Option<f64>,
    pub estimated_requests_5h: PlanValues<u64>,
    pub reason: String,
    pub caveat: Option<String>,
    pub observed_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AvailabilityStatus {
    Available,
    RegionRestricted,
    Temporary,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvailabilityInfo {
    pub status: AvailabilityStatus,
    pub limited_regions: Option<bool>,
    pub reason: String,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CampaignStatus {
    LimitedTime,
    Permanent,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignInfo {
    pub status: CampaignStatus,
    pub reason: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelModalities {
    pub input: Vec<String>,
    pub output: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelCapabilities {
    pub tools: bool,
    pub reasoning: bool,
    pub structured_output: bool,
    pub reasoning_efforts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceEvidence {
    pub source: SourceKind,
    pub url: String,
    pub field: String,
    pub observed_at: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRecord {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub upstream_provider: Option<String>,
    pub canonical_id: Option<String>,
    pub model_type: Option<String>,
    pub description: Option<String>,
    pub family: Option<String>,
    pub created_at: Option<i64>,
    pub release_date: Option<String>,
    pub last_updated: Option<String>,
    pub knowledge: Option<String>,
    pub open_weights: Option<bool>,
    pub context_limit: Option<u64>,
    pub input_limit: Option<u64>,
    pub output_limit: Option<u64>,
    pub pricing: PricingInfo,
    pub usage: UsageInfo,
    pub availability: AvailabilityInfo,
    pub campaign: CampaignInfo,
    pub training_on_data: Option<bool>,
    pub zero_data_retention: Option<bool>,
    pub featured: bool,
    pub modalities: ModelModalities,
    pub capabilities: ModelCapabilities,
    pub recommended_api: Option<String>,
    pub raw_status: Option<String>,
    pub verified_at: String,
    pub sources: Vec<SourceEvidence>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Summary {
    pub total_models: usize,
    pub unlimited_models: usize,
    pub free_models: usize,
    pub free_unlimited_models: usize,
    pub free_limited_models: usize,
    pub paid_models: usize,
    pub limited_models: usize,
    pub unknown_models: usize,
    pub region_restricted_models: usize,
    pub temporary_models: usize,
}

impl Summary {
    pub fn from_models(models: &[ModelRecord]) -> Self {
        let mut summary = Summary::default();
        summary.total_models = models.len();
        for model in models {
            if model.usage.status == UsageStatus::Unlimited {
                summary.unlimited_models += 1;
            }
            if model.usage.status == UsageStatus::Limited {
                summary.limited_models += 1;
            }
            if model.usage.status == UsageStatus::Unknown {
                summary.unknown_models += 1;
            }
            match model.pricing.status {
                PricingStatus::Free => {
                    summary.free_models += 1;
                    match model.usage.status {
                        UsageStatus::Unlimited => summary.free_unlimited_models += 1,
                        UsageStatus::Limited => summary.free_limited_models += 1,
                        UsageStatus::Unknown => {}
                    }
                }
                PricingStatus::Paid => summary.paid_models += 1,
                PricingStatus::Unknown => {}
            }
            if model.availability.status == AvailabilityStatus::RegionRestricted {
                summary.region_restricted_models += 1;
            }
            if model.availability.status == AvailabilityStatus::Temporary
                || model.campaign.status == CampaignStatus::LimitedTime
            {
                summary.temporary_models += 1;
            }
        }
        summary
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    ModelAdded,
    ModelRemoved,
    UnlimitedGained,
    UnlimitedLost,
    PricingChanged,
    CampaignChanged,
    RegionChanged,
    AvailabilityChanged,
}

impl ChangeKind {
    pub fn label(self) -> &'static str {
        match self {
            ChangeKind::ModelAdded => "New model",
            ChangeKind::ModelRemoved => "Model removed",
            ChangeKind::UnlimitedGained => "Became unlimited",
            ChangeKind::UnlimitedLost => "Lost unlimited status",
            ChangeKind::PricingChanged => "Pricing changed",
            ChangeKind::CampaignChanged => "Campaign changed",
            ChangeKind::RegionChanged => "Regional availability changed",
            ChangeKind::AvailabilityChanged => "Availability changed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeRecord {
    pub id: u64,
    pub snapshot_id: u64,
    pub model_id: String,
    pub model_name: String,
    pub kind: ChangeKind,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub detected_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelDetail {
    pub model: ModelRecord,
    pub changes: Vec<ChangeRecord>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncInfo {
    pub last_success_at: Option<String>,
    pub last_attempt_at: Option<String>,
    pub last_attempt_ok: bool,
    pub model_count: usize,
    pub changes_detected: usize,
    pub duration_ms: u64,
    pub warnings: Vec<String>,
    pub used_cached_models: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Freshness {
    pub data_age_seconds: Option<i64>,
    pub stale: bool,
    pub stale_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardData {
    pub models: Vec<ModelRecord>,
    pub summary: Summary,
    pub recent_changes: Vec<ChangeRecord>,
    pub source_health: Vec<SourceHealth>,
    pub last_sync: Option<SyncInfo>,
    pub settings: crate::models::settings::AppSettings,
    pub sync_in_progress: bool,
    pub freshness: Freshness,
    pub has_data: bool,
    pub generated_at: String,
}
