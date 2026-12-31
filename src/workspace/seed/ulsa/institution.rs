use crate::institution::model::{
    Area, AvailabilityWindow, Demand, Group, Institution, Space, Subject, Teacher,
};
use crate::temporal::{WeekCalendar, Weekday};

use super::template::at;

pub(super) fn ulsa_institution(calendar: WeekCalendar) -> Institution {
    Institution::builder(calendar)
        .max_group_size(30)
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("comp", "Computación").unwrap())
        .area(Area::new("dis", "Diseño").unwrap())
        .area(Area::new("idi", "Idiomas").unwrap())
        .subject(Subject::new("mate-1", "Matemática I", "mat", 4, ["aula"]).unwrap())
        .subject(
            Subject::new("prog-1", "Programación I", "comp", 3, ["lab", "computo"]).unwrap(),
        )
        .subject(Subject::new("dibujo-1", "Dibujo Técnico", "dis", 4, ["taller", "dibujo"]).unwrap())
        .subject(Subject::new("ingles-1", "Inglés I", "idi", 6, ["aula"]).unwrap())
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
        .demand(Demand::new("mate-1", "Diurno", 28))
        .demand(Demand::new("prog-1", "Diurno", 26))
        .demand(Demand::new("dibujo-1", "Diurno", 24))
        .demand(Demand::new("ingles-1", "Diurno", 27))
        .group(
            Group::new("mate-1-G1", "mate-1", "Diurno", 28, 4, Some("t-mate".into()), ["aula"])
                .unwrap(),
        )
        .group(
            Group::new("prog-1-G1", "prog-1", "Diurno", 26, 3, None, ["lab", "computo"])
                .unwrap(),
        )
        .group(
            Group::new(
                "dibujo-1-G1",
                "dibujo-1",
                "Diurno",
                24,
                4,
                Some("t-dibujo".into()),
                ["taller", "dibujo"],
            )
            .unwrap()
            .with_same_day_sessions(true)
            .with_exception_reason("taller de dibujo"),
        )
        .group(
            Group::new(
                "ingles-1-G1",
                "ingles-1",
                "Diurno",
                27,
                6,
                Some("t-ingles".into()),
                ["aula"],
            )
            .unwrap(),
        )
        .build()
        .expect("el seed de ULSA es un modelo válido")
}
