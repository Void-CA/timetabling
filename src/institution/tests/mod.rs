use std::collections::BTreeSet;

use super::*;
use crate::temporal::{
    DTime, DTimeSpan, DayPattern, DayTemplate, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

mod evaluation;
mod exceptions;
mod model;
mod session;
mod validation;

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn ulsa_template() -> DayTemplate {
    DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![break_pause(20), eating_break_pause(80), break_pause(20)],
    )
    .unwrap()
}

fn calendar() -> WeekCalendar {
    let pattern = DayPattern::new("ulsa", ulsa_template()).unwrap();
    let patterns = [(pattern.name().to_string(), pattern)]
        .into_iter()
        .collect();
    let week = Weekday::ALL
        .into_iter()
        .map(|day| (day, "ulsa".to_string()))
        .collect();
    WeekCalendar::new(patterns, week)
}

fn base_institution() -> Institution {
    Institution::builder(calendar())
        .area(Area::new("comp", "Computación").unwrap())
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("prog", "Programación", "comp").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat").unwrap())
        .cohort(Cohort::new("igi-1", "IGI I año").unwrap())
        .student_group(StudentGroup::new("igi-1-a", "igi-1", 30).unwrap())
        .space(Space::new("a101", "A101", 40, set(&["aula", "proyector"]), None).unwrap())
        .space(Space::new("lab", "Laboratorio", 35, set(&["lab", "computo"]), None).unwrap())
        .teacher(Teacher::new("t1", "Ana", set(&["comp"]), None, None).unwrap())
        .teacher(Teacher::new("t2", "Luis", set(&["mat"]), None, None).unwrap())
        .section(
            Section::new(
                "mates-1",
                "mate",
                vec!["igi-1-a".into()],
                0,
                4,
                Some("t2".into()),
                set(&["aula"]),
            )
            .unwrap(),
        )
        .section(
            Section::new(
                "prog-1",
                "prog",
                vec!["igi-1-a".into()],
                2,
                3,
                None,
                set(&["lab", "computo"]),
            )
            .unwrap(),
        )
        .build()
        .unwrap()
}

fn valid_plan() -> WeeklyPlan {
    WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ])
}

fn has_violation(report: &ValidationReport, predicate: impl Fn(&Violation) -> bool) -> bool {
    report.violations.iter().any(predicate)
}
