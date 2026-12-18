use crate::temporal::BlockKind;
use crate::temporal::template::{DayTemplate, LunchPolicy, PauseRule, PauseStartWindow};
use crate::temporal::time::{DTime, DTimeSpan};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PauseSpec {
    pub kind: BlockKind,
    pub minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub start: DTime,
    pub end: DTime,
    pub period_minutes: u32,
    pub group_size: u32,
    pub lunch_policy: LunchPolicy,
    pub lunch_window: PauseStartWindow,
    pub pauses: Vec<PauseSpec>,
}

impl Preset {
    pub fn template(&self) -> DayTemplate {
        let pauses = self
            .pauses
            .iter()
            .map(|pause| {
                let window = if pause.kind == BlockKind::EatingBreak {
                    Some(self.lunch_window)
                } else {
                    None
                };

                PauseRule::with_start_window(
                    pause.kind,
                    DTimeSpan::from_minutes(pause.minutes),
                    window,
                )
                .expect("pausa de preset válida")
            })
            .collect();

        DayTemplate::new(
            self.start,
            self.end,
            DTimeSpan::from_minutes(self.period_minutes),
            self.group_size,
            pauses,
        )
        .expect("preset válido")
        .with_lunch_policy(self.lunch_policy)
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::temporal::day::BlockKind;

    #[test]
    fn los_presets_son_validos() {
        for preset in all_ulsa_presets() {
            let schedule = preset.template().build().unwrap();
            let lunch = schedule
                .blocks()
                .iter()
                .find(|block| block.kind() == BlockKind::EatingBreak)
                .unwrap();

            assert_eq!(lunch.duration(), DTimeSpan::from_minutes(80));
        }
    }

    #[test]
    fn ulsa_2026_y_2027_difieren_en_el_inicio() {
        assert_eq!(ulsa_2026().start, at(8, 0));
        assert_eq!(ulsa_2027().start, at(8, 10));
        assert_eq!(ulsa_2026().end, at(17, 0));
        assert_eq!(ulsa_2027().end, at(17, 0));
    }
}
