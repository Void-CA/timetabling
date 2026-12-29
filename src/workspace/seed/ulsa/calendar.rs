use crate::temporal::{DayPattern, ReservedWindow, WeekCalendar, Weekday};

use super::template::{at, ulsa_day_template};

pub(super) fn ulsa_calendar() -> WeekCalendar {
    let template = ulsa_day_template();
    let pattern = DayPattern::new(template).expect("la jornada base ULSA es válida");
    WeekCalendar::new(
        pattern,
        [Weekday::Friday, Weekday::Saturday, Weekday::Sunday],
    )
    .with_reserved(vec![ReservedWindow::new(
        Weekday::Wednesday,
        at(15, 0),
        at(16, 40),
        "actividades institucionales",
    )])
}
