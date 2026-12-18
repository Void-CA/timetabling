use crate::institution::model::{
    Area, AvailabilityWindow, Cohort, Institution, Section, Space, StudentGroup, Subject, Teacher,
};
use crate::institution::plan::{SessionAssignment, WeeklyPlan};
use crate::temporal::{
    DTime, DayPattern, DayTemplate, ReservedWindow, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

use super::model::Workspace;
use super::provenance::{ProvenanceKey, ProvenanceRecord, ProvenanceRegistry};

pub const DEFAULT_WORKSPACE_ID: &str = "default";

/// Configuración paramétrica inicial de ULSA para explorar la aplicación.
///
/// Es un seed editable en código, no una carga de datos externa.
pub fn ulsa_default_workspace() -> Workspace {
    let template = ulsa_day_template();
    let pattern = DayPattern::new(template).expect("la jornada base ULSA es válida");
    let calendar = WeekCalendar::new(
        pattern,
        [Weekday::Friday, Weekday::Saturday, Weekday::Sunday],
    )
    .with_reserved(vec![ReservedWindow::new(
        Weekday::Wednesday,
        at(15, 0),
        at(16, 40),
        "actividades institucionales",
    )]);

    let institution = Institution::builder(calendar)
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
        .expect("el seed de ULSA es un modelo válido");

    let plan = WeeklyPlan::new(vec![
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
    ]);

    let provenance = seed_provenance(&institution);

    Workspace::new(
        DEFAULT_WORKSPACE_ID,
        "ULSA — semana ejemplo",
        institution,
        plan,
    )
    .with_provenance(provenance)
}

fn seed_provenance(institution: &Institution) -> ProvenanceRegistry {
    let mut registry = ProvenanceRegistry::new();
    let entity_record = ProvenanceRecord::assumption(
        "seed ULSA de ejemplo",
        Some("Dato de ejemplo para exploración; no es un inventario institucional confirmado."),
    );

    registry.insert(
        ProvenanceKey::parameter("calendar.pattern"),
        ProvenanceRecord::assumption(
            "escenario base de ejemplo 08:00–16:40",
            Some(
                "La referencia 08:10–17:00 se documenta como escenario alternativo; no se infiere equivalencia.",
            ),
        ),
    );
    for path in [
        "calendar.excluded_weekdays",
        "calendar.reserved",
        "session_policy",
        "load_policy",
        "plan",
    ] {
        registry.insert(ProvenanceKey::parameter(path), entity_record.clone());
    }

    for area in &institution.areas {
        registry.insert(
            ProvenanceKey::entity("area", &area.id),
            entity_record.clone(),
        );
    }
    for subject in &institution.subjects {
        registry.insert(
            ProvenanceKey::entity("subject", &subject.id),
            entity_record.clone(),
        );
    }
    for cohort in &institution.cohorts {
        registry.insert(
            ProvenanceKey::entity("cohort", &cohort.id),
            entity_record.clone(),
        );
    }
    for group in &institution.student_groups {
        registry.insert(
            ProvenanceKey::entity("student_group", &group.id),
            entity_record.clone(),
        );
    }
    for space in &institution.spaces {
        registry.insert(
            ProvenanceKey::entity("space", &space.id),
            entity_record.clone(),
        );
    }
    for teacher in &institution.teachers {
        registry.insert(
            ProvenanceKey::entity("teacher", &teacher.id),
            entity_record.clone(),
        );
    }
    for section in &institution.sections {
        registry.insert(
            ProvenanceKey::entity("section", &section.id),
            entity_record.clone(),
        );
    }

    registry
}

fn ulsa_day_template() -> DayTemplate {
    DayTemplate::new(
        at(8, 0),
        at(16, 40),
        crate::temporal::DTimeSpan::from_minutes(50),
        2,
        vec![break_pause(20), eating_break_pause(80), break_pause(20)],
    )
    .unwrap()
}

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).expect("hora válida")
}
