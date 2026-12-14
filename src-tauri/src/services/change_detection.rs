use std::collections::BTreeMap;

use crate::models::{
    AvailabilityStatus, CampaignStatus, ChangeKind, ChangeRecord, ModelRecord, PricingStatus,
    UsageStatus,
};

/// Compare two complete snapshots and produce deterministic change records.
///
/// The first snapshot has no baseline and should not call this function.
pub fn detect_changes(
    previous: &[ModelRecord],
    current: &[ModelRecord],
    detected_at: &str,
) -> Vec<ChangeRecord> {
    let previous_by_id: BTreeMap<&str, &ModelRecord> = previous
        .iter()
        .map(|model| (model.id.as_str(), model))
        .collect();
    let current_by_id: BTreeMap<&str, &ModelRecord> = current
        .iter()
        .map(|model| (model.id.as_str(), model))
        .collect();

    let mut changes = Vec::new();
    for (id, model) in &current_by_id {
        match previous_by_id.get(id) {
            None => changes.push(change(
                model,
                ChangeKind::ModelAdded,
                "model",
                None,
                Some(format!(
                    "{} · {} · {}",
                    model.name,
                    pricing_label(model),
                    usage_label(model)
                )),
                detected_at,
            )),
            Some(previous) => {
                compare_usage(&mut changes, previous, model, detected_at);
                compare_pricing(&mut changes, previous, model, detected_at);
                compare_campaign(&mut changes, previous, model, detected_at);
                compare_regions(&mut changes, previous, model, detected_at);
                compare_availability(&mut changes, previous, model, detected_at);
            }
        }
    }

    for (id, model) in &previous_by_id {
        if !current_by_id.contains_key(id) {
            changes.push(change(
                model,
                ChangeKind::ModelRemoved,
                "model",
                Some(model.name.clone()),
                None,
                detected_at,
            ));
        }
    }

    changes.sort_by(|left, right| {
        left.model_id
            .cmp(&right.model_id)
            .then_with(|| format!("{:?}", left.kind).cmp(&format!("{:?}", right.kind)))
    });
    changes
}

fn compare_usage(
    changes: &mut Vec<ChangeRecord>,
    previous: &ModelRecord,
    current: &ModelRecord,
    detected_at: &str,
) {
    if previous.usage.status == current.usage.status {
        return;
    }
    let kind = match (previous.usage.status, current.usage.status) {
        (_, UsageStatus::Unlimited) => ChangeKind::UnlimitedGained,
        (UsageStatus::Unlimited, _) => ChangeKind::UnlimitedLost,
        _ => return,
    };
    changes.push(change(
        current,
        kind,
        "usage_limit",
        Some(usage_label(previous)),
        Some(usage_label(current)),
        detected_at,
    ));
}

fn compare_pricing(
    changes: &mut Vec<ChangeRecord>,
    previous: &ModelRecord,
    current: &ModelRecord,
    detected_at: &str,
) {
    let same_status = previous.pricing.status == current.pricing.status;
    let same_values = previous.pricing.input_per_million == current.pricing.input_per_million
        && previous.pricing.output_per_million == current.pricing.output_per_million
        && previous.pricing.cache_read_per_million == current.pricing.cache_read_per_million
        && previous.pricing.cache_write_per_million == current.pricing.cache_write_per_million
        && previous.pricing.has_multipliers == current.pricing.has_multipliers;
    if same_status && same_values {
        return;
    }
    changes.push(change(
        current,
        ChangeKind::PricingChanged,
        "pricing",
        Some(pricing_label(previous)),
        Some(pricing_label(current)),
        detected_at,
    ));
}

fn compare_campaign(
    changes: &mut Vec<ChangeRecord>,
    previous: &ModelRecord,
    current: &ModelRecord,
    detected_at: &str,
) {
    if previous.campaign.status == current.campaign.status {
        return;
    }
    changes.push(change(
        current,
        ChangeKind::CampaignChanged,
        "campaign",
        Some(campaign_label(previous.campaign.status)),
        Some(campaign_label(current.campaign.status)),
        detected_at,
    ));
}

fn compare_regions(
    changes: &mut Vec<ChangeRecord>,
    previous: &ModelRecord,
    current: &ModelRecord,
    detected_at: &str,
) {
    if previous.availability.limited_regions == current.availability.limited_regions {
        return;
    }
    changes.push(change(
        current,
        ChangeKind::RegionChanged,
        "limited_regions",
        Some(region_label(previous.availability.limited_regions)),
        Some(region_label(current.availability.limited_regions)),
        detected_at,
    ));
}

fn compare_availability(
    changes: &mut Vec<ChangeRecord>,
    previous: &ModelRecord,
    current: &ModelRecord,
    detected_at: &str,
) {
    if previous.availability.status == current.availability.status {
        return;
    }
    // Region changes are already reported with more specific detail.
    if matches!(
        (previous.availability.status, current.availability.status),
        (AvailabilityStatus::RegionRestricted, _) | (_, AvailabilityStatus::RegionRestricted)
    ) {
        return;
    }
    changes.push(change(
        current,
        ChangeKind::AvailabilityChanged,
        "availability",
        Some(availability_label(previous.availability.status)),
        Some(availability_label(current.availability.status)),
        detected_at,
    ));
}

fn change(
    model: &ModelRecord,
    kind: ChangeKind,
    field: &str,
    old_value: Option<String>,
    new_value: Option<String>,
    detected_at: &str,
) -> ChangeRecord {
    ChangeRecord {
        id: 0,
        snapshot_id: 0,
        model_id: model.id.clone(),
        model_name: model.name.clone(),
        kind,
        field: field.into(),
        old_value,
        new_value,
        detected_at: detected_at.to_string(),
    }
}

pub fn pricing_label(model: &ModelRecord) -> String {
    match model.pricing.status {
        PricingStatus::Free => "Free".into(),
        PricingStatus::Paid => format!(
            "Paid (${} input / ${} output per 1M)",
            number(model.pricing.input_per_million),
            number(model.pricing.output_per_million)
        ),
        PricingStatus::Unknown => "Unknown".into(),
    }
}

pub fn usage_label(model: &ModelRecord) -> String {
    match model.usage.status {
        UsageStatus::Unlimited => "Unlimited".into(),
        UsageStatus::Limited => "Limited".into(),
        UsageStatus::Unknown => "Unknown".into(),
    }
}

fn campaign_label(status: CampaignStatus) -> String {
    match status {
        CampaignStatus::LimitedTime => "Limited time".into(),
        CampaignStatus::Permanent => "Permanent".into(),
        CampaignStatus::Unknown => "Unknown".into(),
    }
}

fn availability_label(status: AvailabilityStatus) -> String {
    match status {
        AvailabilityStatus::Available => "Available".into(),
        AvailabilityStatus::RegionRestricted => "Region restricted".into(),
        AvailabilityStatus::Temporary => "Temporary".into(),
        AvailabilityStatus::Unknown => "Unknown".into(),
    }
}

fn region_label(limited: Option<bool>) -> String {
    match limited {
        Some(true) => "Limited regions".into(),
        Some(false) => "No regional restriction".into(),
        None => "Unknown".into(),
    }
}

fn number(value: Option<f64>) -> String {
    match value {
        Some(value) if value.fract() == 0.0 => format!("{value:.0}"),
        Some(value) => format!("{value:.4}"),
        None => "?".into(),
    }
}
