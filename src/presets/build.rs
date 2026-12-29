use crate::temporal::BlockKind;
use crate::temporal::template::{DayTemplate, PauseRule};
use crate::temporal::time::DTimeSpan;

use super::model::Preset;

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
