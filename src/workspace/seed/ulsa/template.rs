use crate::temporal::{DTime, DayTemplate, break_pause, eating_break_pause};

pub(super) fn ulsa_day_template() -> DayTemplate {
    DayTemplate::new(
        at(8, 0),
        at(16, 40),
        crate::temporal::DTimeSpan::from_minutes(50),
        2,
        vec![break_pause(20), eating_break_pause(80), break_pause(20)],
    )
    .unwrap()
}

pub(super) fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).expect("hora válida")
}
