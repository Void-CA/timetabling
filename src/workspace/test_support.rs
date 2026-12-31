use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::institution::model::{Area, Demand, Institution, Space, SpaceKind, Subject, Teacher};
use crate::institution::plan::WeeklyPlan;
use crate::temporal::{
    DTime, DTimeSpan, DayPattern, DayTemplate, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

pub(crate) fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

pub(crate) fn calendar_week() -> WeekCalendar {
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![break_pause(20), eating_break_pause(80), break_pause(20)],
    )
    .unwrap();
    let pattern = DayPattern::new(template).unwrap();
    WeekCalendar::new(
        pattern,
        [Weekday::Friday, Weekday::Saturday, Weekday::Sunday],
    )
}

pub(crate) fn flow_workspace() -> Workspace {
    let institution = Institution::builder(calendar_week())
        .max_group_size(20)
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("comp", "Computación").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("prog", "Programación", "comp", 3, SpaceKind::SalonComputo).unwrap())
        .demand(Demand::new("mate", 1, "Diurno", 60))
        .demand(Demand::new("prog", 1, "Diurno", 25))
        .space(Space::new("a101", "A101", 40, SpaceKind::Aula, None).unwrap())
        .teacher(Teacher::new("t1", "Docente", ["mat", "comp"], None, None).unwrap())
        .build()
        .unwrap();

    Workspace::new("test", "Test", institution, WeeklyPlan::default())
}

pub(crate) fn temp_database_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("reloj válido")
        .as_nanos();

    std::env::temp_dir().join(format!(
        "timetabling-test-{}-{nanos}.sqlite",
        std::process::id()
    ))
}
