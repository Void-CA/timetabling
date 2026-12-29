use std::collections::BTreeSet;

use timetabling::institution::{
    Area, AvailabilityWindow, Cohort, Institution, Section, SessionAssignment, Space, StudentGroup,
    Subject, Teacher, Violation, WeeklyPlan,
};
use timetabling::temporal::{
    DTime, DTimeSpan, DayPattern, DayTemplate, ReservedWindow, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

pub(super) fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

pub(super) fn tags(items: &[&str]) -> BTreeSet<String> {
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

pub(super) fn base_week() -> WeekCalendar {
    let pattern = DayPattern::new(ulsa_template()).unwrap();
    WeekCalendar::new(
        pattern,
        [Weekday::Friday, Weekday::Saturday, Weekday::Sunday],
    )
}

pub(super) fn full_institution() -> Institution {
    let calendar = base_week().with_reserved(vec![ReservedWindow::new(
        Weekday::Wednesday,
        at(15, 0),
        at(16, 40),
        "actividades institucionales",
    )]);

    Institution::builder(calendar)
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("comp", "Computación").unwrap())
        .area(Area::new("dis", "Diseño").unwrap())
        .area(Area::new("idi", "Idiomas").unwrap())
        .subject(Subject::new("mate-1", "Matemática I", "mat").unwrap())
        .subject(Subject::new("prog-1", "Programación I", "comp").unwrap())
        .subject(Subject::new("dibujo-1", "Dibujo Técnico", "dis").unwrap())
        .subject(Subject::new("ingles-1", "Inglés I", "idi").unwrap())
        .cohort(Cohort::new("igi-1", "IGI I año").unwrap())
        .student_group(StudentGroup::new("igi-1-a", "igi-1", 30).unwrap())
        .student_group(StudentGroup::new("igi-1-b", "igi-1", 28).unwrap())
        .space(Space::new("a101", "A101", 40, tags(&["aula", "proyector"]), None).unwrap())
        .space(
            Space::new(
                "lab",
                "Laboratorio de cómputo",
                35,
                tags(&["lab", "computo"]),
                None,
            )
            .unwrap(),
        )
        .space(
            Space::new(
                "taller",
                "Taller de dibujo",
                30,
                tags(&["taller", "dibujo"]),
                None,
            )
            .unwrap(),
        )
        .teacher(
            Teacher::new(
                "t-mate",
                "Docente de Matemática y Computación",
                tags(&["mat", "comp"]),
                None,
                None,
            )
            .unwrap(),
        )
        .teacher(
            Teacher::new(
                "t-comp",
                "Docente de apoyo",
                tags(&["comp"]),
                Some(vec![
                    AvailabilityWindow::new(Weekday::Monday, at(13, 0), at(16, 40)).unwrap(),
                ]),
                None,
            )
            .unwrap(),
        )
        .teacher(Teacher::new("t-dibujo", "Docente de Dibujo", tags(&["dis"]), None, None).unwrap())
        .teacher(Teacher::new("t-ingles", "Docente de Inglés", tags(&["idi"]), None, None).unwrap())
        .section(
            Section::new(
                "mate-1-a",
                "mate-1",
                vec!["igi-1-a".into()],
                0,
                4,
                Some("t-mate".into()),
                tags(&["aula"]),
            )
            .unwrap(),
        )
        .section(
            Section::new(
                "prog-1-a",
                "prog-1",
                vec!["igi-1-a".into()],
                2,
                3,
                None,
                tags(&["lab", "computo"]),
            )
            .unwrap(),
        )
        .section(
            Section::new(
                "dibujo-1-a",
                "dibujo-1",
                vec!["igi-1-b".into()],
                0,
                4,
                Some("t-dibujo".into()),
                tags(&["taller", "dibujo"]),
            )
            .unwrap()
            .with_same_day_sessions(true)
            .with_exception_reason("taller de dibujo"),
        )
        .section(
            Section::new(
                "ingles-1-a",
                "ingles-1",
                vec!["igi-1-a".into()],
                0,
                6,
                Some("t-ingles".into()),
                tags(&["aula"]),
            )
            .unwrap()
            .with_session_layout_override(vec![3, 3])
            .with_exception_reason("excepción de sección"),
        )
        .build()
        .unwrap()
}

pub(super) fn full_plan() -> WeeklyPlan {
    WeeklyPlan::new(vec![
        SessionAssignment::new("mate-1-a", 0, Weekday::Monday, at(8, 0), "a101", "t-mate"),
        SessionAssignment::new("mate-1-a", 1, Weekday::Tuesday, at(10, 0), "a101", "t-mate"),
        SessionAssignment::new("prog-1-a", 0, Weekday::Monday, at(13, 0), "lab", "t-mate"),
        SessionAssignment::new(
            "dibujo-1-a",
            0,
            Weekday::Thursday,
            at(8, 0),
            "taller",
            "t-dibujo",
        ),
        SessionAssignment::new(
            "dibujo-1-a",
            1,
            Weekday::Thursday,
            at(10, 0),
            "taller",
            "t-dibujo",
        ),
        SessionAssignment::new(
            "ingles-1-a",
            0,
            Weekday::Wednesday,
            at(8, 50),
            "a101",
            "t-ingles",
        ),
        SessionAssignment::new(
            "ingles-1-a",
            1,
            Weekday::Thursday,
            at(13, 0),
            "a101",
            "t-ingles",
        ),
    ])
}

pub(super) fn conflict_institution() -> Institution {
    let calendar = base_week().with_reserved(vec![ReservedWindow::new(
        Weekday::Monday,
        at(15, 0),
        at(16, 40),
        "actividades institucionales",
    )]);

    Institution::builder(calendar)
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("comp", "Computación").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat").unwrap())
        .subject(Subject::new("prog", "Programación", "comp").unwrap())
        .cohort(Cohort::new("g1", "Cohorte 1").unwrap())
        .student_group(StudentGroup::new("g1-a", "g1", 30).unwrap())
        .space(Space::new("a101", "A101", 40, tags(&["aula"]), None).unwrap())
        .space(Space::new("small", "Aula pequeña", 10, tags(&[]), None).unwrap())
        .teacher(Teacher::new("t2", "Docente", tags(&["mat"]), None, None).unwrap())
        .teacher(Teacher::new("t1", "Docente de Computación", tags(&["comp"]), None, None).unwrap())
        .section(
            Section::new(
                "mates-1",
                "mate",
                vec!["g1-a".into()],
                0,
                4,
                Some("t2".into()),
                tags(&["aula"]),
            )
            .unwrap(),
        )
        .section(
            Section::new(
                "prog-1",
                "prog",
                vec!["g1-a".into()],
                2,
                3,
                None,
                tags(&["lab", "computo"]),
            )
            .unwrap(),
        )
        .section(
            Section::new(
                "reservada-1",
                "mate",
                vec!["g1-a".into()],
                0,
                2,
                Some("t2".into()),
                tags(&["aula"]),
            )
            .unwrap(),
        )
        .section(
            Section::new(
                "sin-ubicar-1",
                "prog",
                vec!["g1-a".into()],
                0,
                3,
                None,
                tags(&["lab"]),
            )
            .unwrap(),
        )
        .build()
        .unwrap()
}

pub(super) fn has_violation(
    report: &timetabling::institution::ValidationReport,
    predicate: impl Fn(&Violation) -> bool,
) -> bool {
    report.violations.iter().any(predicate)
}

pub(super) fn conflict_plan() -> WeeklyPlan {
    WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Monday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(8, 0), "small", "t2"),
        SessionAssignment::new("reservada-1", 0, Weekday::Monday, at(15, 0), "a101", "t2"),
    ])
}
