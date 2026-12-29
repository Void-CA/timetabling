use crate::institution::model::{
    Area, AvailabilityWindow, Cohort, Institution, Section, Space, StudentGroup, Subject, Teacher,
};
use crate::temporal::{WeekCalendar, Weekday};

use super::template::at;

pub(super) fn ulsa_institution(calendar: WeekCalendar) -> Institution {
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
        .space(Space::new("a101", "A101", 40, ["aula", "proyector"], None).unwrap())
        .space(
            Space::new(
                "lab",
                "Laboratorio de cómputo",
                35,
                ["lab", "computo"],
                None,
            )
            .unwrap(),
        )
        .space(Space::new("taller", "Taller de dibujo", 30, ["taller", "dibujo"], None).unwrap())
        .teacher(
            Teacher::new(
                "t-mate",
                "Docente de Matemática y Computación",
                ["mat", "comp"],
                None,
                None,
            )
            .unwrap(),
        )
        .teacher(
            Teacher::new(
                "t-comp",
                "Docente de apoyo",
                ["comp"],
                Some(vec![
                    AvailabilityWindow::new(Weekday::Monday, at(13, 0), at(16, 40)).unwrap(),
                ]),
                None,
            )
            .unwrap(),
        )
        .teacher(Teacher::new("t-dibujo", "Docente de Dibujo", ["dis"], None, None).unwrap())
        .teacher(Teacher::new("t-ingles", "Docente de Inglés", ["idi"], None, None).unwrap())
        .section(
            Section::new(
                "mate-1-a",
                "mate-1",
                vec!["igi-1-a".into()],
                0,
                4,
                Some("t-mate".into()),
                ["aula"],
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
                ["lab", "computo"],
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
                ["taller", "dibujo"],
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
                ["aula"],
            )
            .unwrap()
            .with_session_layout_override(vec![3, 3])
            .with_exception_reason("excepción de sección"),
        )
        .build()
        .expect("el seed de ULSA es un modelo válido")
}
