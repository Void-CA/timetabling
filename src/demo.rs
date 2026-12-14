use crate::prelude::*;
use crate::temporal::{break_pause, eating_break_pause};
pub fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).expect("hora válida")
}



pub fn ulsa() -> DayTemplate {
    DayTemplate::new(
        at(8, 0),
        at(17, 0),
        DTimeSpan::from_minutes(50),
        2,
        vec![
            break_pause(20),
            eating_break_pause(80),
            break_pause(20),
        ],
    )
    .expect("plantilla válida")
}
