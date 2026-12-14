use axum::Json;

use super::dto::{PresetPauseResponse, PresetResponse, WindowResponse};
use crate::presets::{self, Preset};
use crate::temporal::BlockKind;
use crate::temporal::template::LunchPolicy;

pub(super) async fn presets() -> Json<Vec<PresetResponse>> {
    Json(presets::all().into_iter().map(map_preset).collect())
}

fn map_preset(preset: Preset) -> PresetResponse {
    PresetResponse {
        id: preset.id.to_string(),
        name: preset.name.to_string(),
        start: preset.start.to_string(),
        end: preset.end.to_string(),
        period_minutes: preset.period_minutes,
        group_size: preset.group_size,
        lunch_policy: lunch_policy_name(preset.lunch_policy).to_string(),
        lunch_window: WindowResponse {
            earliest: preset.lunch_window.earliest().to_string(),
            latest: preset.lunch_window.latest().to_string(),
        },
        pauses: preset
            .pauses
            .into_iter()
            .map(|pause| PresetPauseResponse {
                kind: block_kind_name(pause.kind).to_string(),
                minutes: pause.minutes,
            })
            .collect(),
    }
}

fn lunch_policy_name(policy: LunchPolicy) -> &'static str {
    match policy {
        LunchPolicy::Always => "always",
        LunchPolicy::RequiredIfAtLeast(_) => "requiredFrom6Hours",
        LunchPolicy::Optional => "optional",
    }
}

fn block_kind_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Academic => "academic",
        BlockKind::Break => "break",
        BlockKind::EatingBreak => "eatingBreak",
        BlockKind::Unavailable => "unavailable",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expone_los_dos_presets_ulsa() {
        let presets = presets::all()
            .into_iter()
            .map(map_preset)
            .collect::<Vec<_>>();

        assert_eq!(presets.len(), 2);
        assert_eq!(presets[0].id, "ulsa-2026");
        assert_eq!(presets[0].start, "08:00");
        assert_eq!(presets[1].id, "ulsa-2027");
        assert_eq!(presets[1].start, "08:10");
        assert_eq!(presets[0].lunch_window.earliest, "11:00");
        assert_eq!(presets[0].lunch_window.latest, "13:00");
    }
}
