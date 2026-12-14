export type PageKey =
  | "overview"
  | "unlimited"
  | "free"
  | "models"
  | "changes"
  | "settings";

export type SourceKind = "models_endpoint" | "console_page" | "docs";
export type SourceStatus = "healthy" | "stale" | "error" | "unavailable";
export type PricingStatus = "free" | "paid" | "unknown";
export type UsageStatus = "unlimited" | "limited" | "unknown";
export type AvailabilityStatus =
  | "available"
  | "region_restricted"
  | "temporary"
  | "unknown";
export type CampaignStatus = "limited_time" | "permanent" | "unknown";
export type ChangeKind =
  | "model_added"
  | "model_removed"
  | "unlimited_gained"
  | "unlimited_lost"
  | "pricing_changed"
  | "campaign_changed"
  | "region_changed"
  | "availability_changed";

export interface PlanValues<T> {
  go: T | null;
  go_plus: T | null;
  go_teams: T | null;
}

export interface PricingInfo {
  status: PricingStatus;
  input_per_million: number | null;
  output_per_million: number | null;
  cache_read_per_million: number | null;
  cache_write_per_million: number | null;
  has_multipliers: boolean;
  currency: string;
  reason: string;
  observed_at: string;
}

export interface UsageInfo {
  status: UsageStatus;
  scope: string;
  go_monthly_usd: number | null;
  go_plus_monthly_usd: number | null;
  go_teams_monthly_usd: number | null;
  console_go_monthly_usd: number | null;
  console_go_plus_monthly_usd: number | null;
  estimated_requests_5h: PlanValues<number>;
  reason: string;
  caveat: string | null;
  observed_at: string;
}

export interface AvailabilityInfo {
  status: AvailabilityStatus;
  limited_regions: boolean | null;
  reason: string;
  notes: string[];
}

export interface CampaignInfo {
  status: CampaignStatus;
  reason: string;
  evidence: string[];
}

export interface ModelModalities {
  input: string[];
  output: string[];
}

export interface ModelCapabilities {
  tools: boolean;
  reasoning: boolean;
  structured_output: boolean;
  reasoning_efforts: string[];
}

export interface SourceEvidence {
  source: SourceKind;
  url: string;
  field: string;
  observed_at: string;
  detail: string;
}

export interface ModelRecord {
  id: string;
  name: string;
  provider: string;
  upstream_provider: string | null;
  canonical_id: string | null;
  model_type: string | null;
  description: string | null;
  family: string | null;
  created_at: number | null;
  release_date: string | null;
  last_updated: string | null;
  knowledge: string | null;
  open_weights: boolean | null;
  context_limit: number | null;
  input_limit: number | null;
  output_limit: number | null;
  pricing: PricingInfo;
  usage: UsageInfo;
  availability: AvailabilityInfo;
  campaign: CampaignInfo;
  training_on_data: boolean | null;
  zero_data_retention: boolean | null;
  featured: boolean;
  modalities: ModelModalities;
  capabilities: ModelCapabilities;
  recommended_api: string | null;
  raw_status: string | null;
  verified_at: string;
  sources: SourceEvidence[];
}

export interface Summary {
  total_models: number;
  unlimited_models: number;
  free_models: number;
  free_unlimited_models: number;
  free_limited_models: number;
  paid_models: number;
  limited_models: number;
  unknown_models: number;
  region_restricted_models: number;
  temporary_models: number;
}

export interface ChangeRecord {
  id: number;
  snapshot_id: number;
  model_id: string;
  model_name: string;
  kind: ChangeKind;
  field: string;
  old_value: string | null;
  new_value: string | null;
  detected_at: string;
}

export interface SourceHealth {
  source: SourceKind;
  label: string;
  url: string;
  status: SourceStatus;
  last_success_at: string | null;
  age_seconds: number | null;
  item_count: number | null;
  message: string | null;
}

export interface SyncInfo {
  last_success_at: string | null;
  last_attempt_at: string | null;
  last_attempt_ok: boolean;
  model_count: number;
  changes_detected: number;
  duration_ms: number;
  warnings: string[];
  used_cached_models: boolean;
}

export interface Freshness {
  data_age_seconds: number | null;
  stale: boolean;
  stale_reason: string | null;
}

export interface AppSettings {
  refreshIntervalMinutes: number;
  notificationsEnabled: boolean;
  notifyNewModels: boolean;
  notifyUnlimitedChanges: boolean;
  notifyPricingChanges: boolean;
  notifyAvailabilityChanges: boolean;
  minimizeToTray: boolean;
  closeToTray: boolean;
  launchAtStartup: boolean;
  widgetEnabled: boolean;
  widgetLocked: boolean;
  widgetX: number | null;
  widgetY: number | null;
}

export interface DashboardData {
  models: ModelRecord[];
  summary: Summary;
  recent_changes: ChangeRecord[];
  source_health: SourceHealth[];
  last_sync: SyncInfo | null;
  settings: AppSettings;
  sync_in_progress: boolean;
  freshness: Freshness;
  has_data: boolean;
  generated_at: string;
}

export interface ModelDetail {
  model: ModelRecord;
  changes: ChangeRecord[];
}

export interface SyncProgress {
  stage: string;
  message: string;
  percent: number;
  at: string;
}

export interface SyncReport {
  modelCount: number;
  changesDetected: number;
  warnings: string[];
  usedCachedSources: boolean;
  durationMs: number;
}

export interface SourceInfo {
  key: string;
  label: string;
  url: string;
}

export interface AppInfo {
  name: string;
  version: string;
  storagePath: string;
  schemaVersion: number;
  sources: SourceInfo[];
}
