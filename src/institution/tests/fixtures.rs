use std::collections::BTreeSet;

use crate::institution::*;
use crate::temporal::{
    DTime, DTimeSpan, DayPattern, DayTemplate, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

pub(super) fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

pub(super) fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}

pub(super) fn ulsa_template() -> DayTemplate {
    DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![break_pause(20), eating_break_pause(80), break_pause(20)],
    )
    .unwrap()
}

pub(super) fn calendar() -> WeekCalendar {
    let pattern = DayPattern::new(ulsa_template()).unwrap();
    WeekCalendar::new(pattern, [Weekday::Sunday])
}

pub(super) fn base_institution() -> Institution {
    Institution::builder(calendar())
        .max_group_size(30)
        .area(Area::new("comp", "Computación").unwrap())
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("prog", "Programación", "comp", 3, SpaceKind::SalonComputo).unwrap())
        .subject(Subject::new("mate", "Matemática", "mat", 4, SpaceKind::Aula).unwrap())
        .space(Space::new("a101", "A101", 40, SpaceKind::Aula, None).unwrap())
        .space(Space::new("lab", "Laboratorio", 35, SpaceKind::SalonComputo, None).unwrap())
        .teacher(Teacher::new("t1", "Ana", set(&["comp"]), None, None).unwrap())
        .teacher(Teacher::new("t2", "Luis", set(&["mat"]), None, None).unwrap())
        .group(
            Group::new(
                "mates-1",
                "mate",
                1,
                "Diurno",
                30,
                4,
                Some("t2".into()),
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .group(
            Group::new(
                "prog-1",
                "prog",
                1,
                "Diurno",
                32,
                3,
                None,
                SpaceKind::SalonComputo,
            )
            .unwrap(),
        )
        .build()
        .unwrap()
}

pub(super) fn valid_plan() -> WeeklyPlan {
    WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ])
}

pub(super) fn has_violation(
    report: &ValidationReport,
    predicate: impl Fn(&Violation) -> bool,
) -> bool {
    report.violations.iter().any(predicate)
}
