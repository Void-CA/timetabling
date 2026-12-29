use crate::temporal::BlockKind;
use crate::temporal::template::LunchPolicy;
use crate::temporal::time::DTime;

use super::model::{PauseSpec, Preset};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).expect("hora válida")
}

fn pauses() -> Vec<PauseSpec> {
    vec![
        PauseSpec {
            kind: BlockKind::Break,
            minutes: 20,
        },
        PauseSpec {
            kind: BlockKind::EatingBreak,
            minutes: 80,
        },
        PauseSpec {
            kind: BlockKind::Break,
            minutes: 20,
        },
    ]
}

pub fn ulsa_2026() -> Preset {
    Preset {
        id: "ulsa-2026",
        name: "ULSA 2026",
        start: at(8, 0),
        end: at(17, 0),
        period_minutes: 50,
        group_size: 2,
        lunch_policy: LunchPolicy::Always,
        lunch_window: LunchPolicy::default_window(),
        pauses: pauses(),
    }
}

pub fn ulsa_2027() -> Preset {
    Preset {
        id: "ulsa-2027",
        name: "ULSA 2027",
        start: at(8, 10),
        end: at(17, 0),
        period_minutes: 50,
        group_size: 2,
        lunch_policy: LunchPolicy::Always,
        lunch_window: LunchPolicy::default_window(),
        pauses: pauses(),
    }
}

pub fn all_ulsa_presets() -> Vec<Preset> {
    vec![ulsa_2026(), ulsa_2027()]
}
