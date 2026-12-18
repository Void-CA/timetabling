use std::collections::BTreeSet;

use timetabling::institution::{
    Area, AvailabilityWindow, Cohort, Institution, ModelError, OverlapKind, Section,
    SessionAssignment, Space, StudentGroup, Subject, Teacher, TeacherGroupPreference,
    TeacherLoadStatus, UnplacedSession, Validator, Violation, WeeklyPlan, WeeklyTableView,
    evaluate_plan,
};
use timetabling::temporal::{
    DTime, DTimeSpan, DayPattern, DayTemplate, ReservedWindow, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn tags(items: &[&str]) -> BTreeSet<String> {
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

fn base_week() -> WeekCalendar {
    let pattern = DayPattern::new(ulsa_template()).unwrap();
    WeekCalendar::new(
        pattern,
        [Weekday::Friday, Weekday::Saturday, Weekday::Sunday],
    )
}

fn full_institution() -> Institution {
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

fn full_plan() -> WeeklyPlan {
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

fn conflict_institution() -> Institution {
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

fn has_violation(
    report: &timetabling::institution::ValidationReport,
    predicate: impl Fn(&Violation) -> bool,
) -> bool {
    report.violations.iter().any(predicate)
}

#[test]
fn flujo_completo_institucional_valido() {
    let institution = full_institution();
    let plan = full_plan();
    let validation = Validator::validate_plan(&institution, &plan);
    let report = evaluate_plan(&institution, &plan);

    assert!(validation.is_valid(), "{validation:?}");
    assert!(report.is_valid());

    assert_eq!(report.coverage.len(), 4);
    assert!(
        report
            .coverage
            .iter()
            .all(|section| section.completion_ratio == 1.0)
    );
    assert_eq!(report.demand.required_sessions, 7);
    assert_eq!(report.demand.scheduled_sessions, 7);
    assert_eq!(report.demand.unplaced_sessions, 0);
    assert_eq!(report.demand.required_periods, 17);
    assert_eq!(report.demand.scheduled_periods, 17);
    assert_eq!(report.demand.unplaced_periods, 0);
    assert_eq!(report.demand.completion_ratio, 1.0);

    let mate_load = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t-mate")
        .unwrap();
    assert_eq!(mate_load.periods, 7);
    assert_eq!(mate_load.status, TeacherLoadStatus::WithinRecommended);

    let unused_load = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t-comp")
        .unwrap();
    assert_eq!(unused_load.periods, 0);
    assert_eq!(unused_load.status, TeacherLoadStatus::WithinRecommended);

    assert_eq!(
        report.teacher_group_preferences,
        vec![TeacherGroupPreference {
            teacher_id: "t-mate".into(),
            student_group_id: "igi-1-a".into(),
            subject_ids: vec!["mate-1".into(), "prog-1".into()],
        }]
    );

    // 4 días × 8 bloques - 2 bloques reservados el miércoles = 30 slots.
    assert_eq!(report.slot_usage.len(), 30);
    assert_eq!(
        report
            .slot_usage
            .iter()
            .filter(|slot| slot.weekday == Weekday::Wednesday)
            .count(),
        6
    );
    assert_eq!(
        report
            .slot_usage
            .iter()
            .filter(|slot| { slot.weekday == Weekday::Wednesday && slot.start >= at(15, 0) })
            .count(),
        0
    );
    assert_eq!(
        report
            .slot_usage
            .iter()
            .map(|slot| slot.sessions)
            .sum::<u32>(),
        17
    );

    let monday_13 = report
        .slot_usage
        .iter()
        .find(|slot| slot.weekday == Weekday::Monday && slot.start == at(13, 0))
        .unwrap();
    assert_eq!(monday_13.sessions, 1);

    let aula = report
        .space_utilization
        .iter()
        .find(|space| space.space_id == "a101")
        .unwrap();
    assert_eq!(aula.used_periods, 10);
    assert_eq!(aula.available_periods, 30);
    assert!((aula.ratio - 10.0 / 30.0).abs() < 1e-6);

    let lab = report
        .space_utilization
        .iter()
        .find(|space| space.space_id == "lab")
        .unwrap();
    assert_eq!(lab.used_periods, 3);
    assert_eq!(lab.available_periods, 30);

    let support = report
        .teacher_utilization
        .iter()
        .find(|teacher| teacher.teacher_id == "t-comp")
        .unwrap();
    assert_eq!(support.used_periods, 0);
    assert_eq!(support.available_periods, 4);

    assert_eq!(report.demand.required_periods, 17);
    assert_eq!(report.demand.scheduled_periods, 17);
    assert_eq!(report.availability_bounds.space_period_bound, 90);
    assert_eq!(report.availability_bounds.teacher_period_bound, 94);
    assert_eq!(report.availability_bounds.peak_space_bound, 3);
    assert_eq!(report.availability_bounds.peak_teacher_bound, 4);
}

fn conflict_plan() -> WeeklyPlan {
    WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Monday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(8, 0), "small", "t2"),
        SessionAssignment::new("reservada-1", 0, Weekday::Monday, at(15, 0), "a101", "t2"),
    ])
}

#[test]
fn flujo_con_conflictos_y_deficit() {
    let institution = conflict_institution();
    let plan = conflict_plan();

    let validation = Validator::validate_plan(&institution, &plan);
    let report = evaluate_plan(&institution, &plan);

    assert!(!validation.is_valid());
    assert!(!report.is_valid());
    assert_eq!(
        validation.unplaced,
        vec![UnplacedSession {
            section_id: "sin-ubicar-1".into(),
            session_index: 0,
            periods: 3,
        }]
    );

    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::SameDaySessions { section_id, weekday: Weekday::Monday }
            if section_id == "mates-1"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::Teacher(teacher),
            ..
        } if teacher == "t2"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::StudentGroup(group),
            ..
        } if group == "g1-a"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::SpaceTooSmall {
            section_id,
            space_id,
            enrollment: 32,
            capacity: 10,
            ..
        } if section_id == "prog-1" && space_id == "small"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::MissingRequiredTag { section_id, tag, .. }
            if section_id == "prog-1" && tag == "lab"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::TeacherNotQualified {
            teacher_id,
            subject_id,
            area_id,
        } if teacher_id == "t2" && subject_id == "prog" && area_id == "comp"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::ReservedWindowOverlap {
            section_id,
            weekday: Weekday::Monday,
            purpose,
            ..
        } if section_id == "reservada-1" && purpose == "actividades institucionales"
    )));

    let reservada = report
        .coverage
        .iter()
        .find(|section| section.section_id == "reservada-1")
        .unwrap();
    assert_eq!(reservada.scheduled_sessions, 0);
    assert_eq!(reservada.unplaced_sessions, 0);
    assert_eq!(reservada.completion_ratio, 0.0);

    let sin_ubicar = report
        .coverage
        .iter()
        .find(|section| section.section_id == "sin-ubicar-1")
        .unwrap();
    assert_eq!(sin_ubicar.scheduled_sessions, 0);
    assert_eq!(sin_ubicar.unplaced_sessions, 1);
    assert_eq!(sin_ubicar.unplaced_periods, 3);

    assert_eq!(report.demand.required_sessions, 5);
    assert_eq!(report.demand.scheduled_sessions, 3);
    assert_eq!(report.demand.unplaced_sessions, 1);
    assert_eq!(report.demand.required_periods, 12);
    assert_eq!(report.demand.scheduled_periods, 7);
    assert_eq!(report.demand.unplaced_periods, 3);
    assert!((report.demand.completion_ratio - 3.0 / 5.0).abs() < 1e-6);
}

#[test]
fn limites_del_modelo_rechazan_parametros_invalidos() {
    let empty_enrollment =
        Section::new("bad", "mate", Vec::new(), 0, 4, None, tags(&["aula"])).unwrap_err();
    assert!(matches!(
        empty_enrollment,
        ModelError::EmptySectionEnrollment { section_id } if section_id == "bad"
    ));

    let unsupported_section =
        Section::new("bad", "mate", vec!["g".into()], 0, 7, None, tags(&["aula"])).unwrap();
    let unsupported_errors = Institution::builder(base_week())
        .section(unsupported_section)
        .build()
        .unwrap_err();
    assert!(unsupported_errors.iter().any(|error| matches!(
        error,
        ModelError::UnsupportedWeeklyPeriods {
            weekly_periods: 7,
            ..
        }
    )));

    let result = Institution::builder(base_week())
        .section(
            Section::new(
                "ghost",
                "missing",
                vec!["missing-group".into()],
                0,
                2,
                None,
                tags(&[]),
            )
            .unwrap(),
        )
        .build();
    let errors = result.unwrap_err();

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownSubject { subject_id, .. } if subject_id == "missing"
    )));
    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownStudentGroup { group_id, .. } if group_id == "missing-group"
    )));
}

#[test]
fn muestra_tabla_semanal_y_reportes_legibles() {
    let institution = full_institution();
    let plan = full_plan();

    let table = WeeklyTableView::new(&institution, &plan).to_string();
    assert!(table.contains("Horario semanal"));
    assert!(table.contains("Lunes"));
    assert!(table.contains("08:00–09:40"));
    assert!(table.contains("Matemática I"));
    assert!(table.contains("Docente de Matemática y Computación"));
    assert!(table.contains("A101"));

    let empty_table = WeeklyTableView::new(&institution, &WeeklyPlan::default()).to_string();
    assert!(empty_table.contains("Sin sesiones asignadas."));

    let validation = Validator::validate_plan(&institution, &plan).to_string();
    assert!(validation.contains("Validación: VÁLIDA"));
    assert!(validation.contains("Sin errores ni violaciones."));

    let report = evaluate_plan(&institution, &plan).to_string();
    assert!(report.contains("Evaluación: VÁLIDA"));
    assert!(report.contains("Demanda: 7/7 sesiones"));
    assert!(report.contains("Carga docente:"));
    assert!(report.contains("Cobertura de demanda:"));
    assert!(report.contains("Utilización de espacios:"));
    assert!(report.contains("Utilización de docentes:"));
    assert!(report.contains("Uso por franja:"));
    assert!(report.contains("Cota de disponibilidad"));
    assert!(report.contains("t-mate"));
    assert!(report.contains("Dentro de lo recomendado"));

    let conflict_institution = conflict_institution();
    let conflict_plan = conflict_plan();
    let conflict_validation =
        Validator::validate_plan(&conflict_institution, &conflict_plan).to_string();
    assert!(conflict_validation.contains("Validación: INVÁLIDA"));
    assert!(conflict_validation.contains("Violaciones"));
    assert!(conflict_validation.contains("Sesiones sin ubicar"));

    let conflict_report = evaluate_plan(&conflict_institution, &conflict_plan).to_string();
    assert!(conflict_report.contains("Evaluación: INVÁLIDA"));
    assert!(conflict_report.contains("Cobertura de demanda:"));
    assert!(conflict_report.contains("Validación:"));
}
