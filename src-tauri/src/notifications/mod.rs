use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::models::{settings::AppSettings, ChangeKind, ChangeRecord};

pub fn notify_changes(
    app: &AppHandle,
    settings: &AppSettings,
    changes: &[ChangeRecord],
) -> Result<(), String> {
    if !settings.notifications_enabled || changes.is_empty() {
        return Ok(());
    }

    let selected: Vec<&ChangeRecord> = changes
        .iter()
        .filter(|change| match change.kind {
            ChangeKind::ModelAdded | ChangeKind::ModelRemoved => settings.notify_new_models,
            ChangeKind::UnlimitedGained | ChangeKind::UnlimitedLost => {
                settings.notify_unlimited_changes
            }
            ChangeKind::PricingChanged => settings.notify_pricing_changes,
            ChangeKind::CampaignChanged
            | ChangeKind::RegionChanged
            | ChangeKind::AvailabilityChanged => settings.notify_availability_changes,
        })
        .collect();

    if selected.is_empty() {
        return Ok(());
    }

    let new_models = selected
        .iter()
        .filter(|change| change.kind == ChangeKind::ModelAdded)
        .count();
    let unlimited = selected
        .iter()
        .filter(|change| {
            matches!(
                change.kind,
                ChangeKind::UnlimitedGained | ChangeKind::UnlimitedLost
            )
        })
        .count();
    let pricing = selected
        .iter()
        .filter(|change| change.kind == ChangeKind::PricingChanged)
        .count();
    let availability = selected
        .iter()
        .filter(|change| {
            matches!(
                change.kind,
                ChangeKind::CampaignChanged
                    | ChangeKind::RegionChanged
                    | ChangeKind::AvailabilityChanged
            )
        })
        .count();

    let mut parts = Vec::new();
    if new_models > 0 {
        parts.push(format!("{new_models} new model{}", plural(new_models)));
    }
    if unlimited > 0 {
        parts.push(format!("{unlimited} unlimited change{}", plural(unlimited)));
    }
    if pricing > 0 {
        parts.push(format!("{pricing} pricing change{}", plural(pricing)));
    }
    if availability > 0 {
        parts.push(format!(
            "{availability} availability change{}",
            plural(availability)
        ));
    }

    app.notification()
        .builder()
        .title("OpenFinite model update")
        .body(parts.join(" · "))
        .show()
        .map_err(|error| format!("could not show notification: {error}"))
}

fn plural(count: usize) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}
