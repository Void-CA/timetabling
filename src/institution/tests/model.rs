use super::*;
use crate::institution::ModelError;
use crate::temporal::{BlockKind, DayPattern, ReservedWindow, WeekCalendar, Weekday};

#[test]
fn reporta_errores_de_integridad_del_modelo() {
    let mut institution = base_institution();
    institution.sections[0].subject_id = "nope".into();
    institution.sections[0].weekly_periods = 7;
    institution.spaces[0].capacity = 0;

    let report = Validator::validate_plan(&institution, &valid_plan());

    assert!(!report.is_valid());
    assert!(report.violations.is_empty());
    assert!(report.unplaced.is_empty());
    assert!(report.model_errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownSubject { subject_id, .. } if subject_id == "nope"
    )));
    assert!(report.model_errors.iter().any(|error| matches!(
        error,
        ModelError::UnsupportedWeeklyPeriods {
            weekly_periods: 7,
            ..
        }
    )));
    assert!(report.model_errors.iter().any(|error| matches!(
        error,
        ModelError::ZeroSpaceCapacity { space_id } if space_id == "a101"
    )));
}

#[test]
fn builder_valida_los_parametros_del_modelo() {
    let result = Institution::builder(calendar())
        .section(
            Section::new(
                "ghost",
                "nope",
                vec!["missing-group".into()],
                0,
                2,
                None,
                set(&[]),
            )
            .unwrap(),
        )
        .build();

    let errors = result.unwrap_err();

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownSubject { subject_id, .. } if subject_id == "nope"
    )));
    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownStudentGroup { group_id, .. } if group_id == "missing-group"
    )));
}

#[test]
fn reporta_calendario_vacio_si_todos_los_dias_estan_excluidos() {
    let mut institution = base_institution();
    let pattern = DayPattern::new(ulsa_template()).unwrap();
    institution.calendar = WeekCalendar::new(pattern, Weekday::ALL);

    let errors = Validator::validate_model(&institution);
    assert!(errors.contains(&ModelError::EmptyCalendar));
}

#[test]
fn construye_institucion_operativamente_inviable_pero_estructuralmente_valida() {
    let institution = Institution::builder(calendar())
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("comp", "Computación").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat").unwrap())
        .cohort(Cohort::new("c1", "Cohorte").unwrap())
        .student_group(StudentGroup::new("g1", "c1", 50).unwrap())
        .space(Space::new("small", "Aula pequeña", 10, set(&["aula"]), None).unwrap())
        .teacher(Teacher::new("t1", "Docente", set(&["comp"]), None, None).unwrap())
        .section(
            Section::new(
                "s1",
                "mate",
                vec!["g1".into()],
                0,
                2,
                Some("t1".into()),
                set(&["aula"]),
            )
            .unwrap(),
        )
        .build()
        .expect("la configuración es estructuralmente válida");

    let plan = WeeklyPlan::new(vec![SessionAssignment::new(
        "s1",
        0,
        Weekday::Monday,
        at(8, 0),
        "small",
        "t1",
    )]);
    let report = Validator::validate_plan(&institution, &plan);

    assert!(report.model_errors.is_empty());
    assert!(
        report
            .violations
            .iter()
            .any(|violation| matches!(violation, Violation::SpaceTooSmall { .. }))
    );
    assert!(
        report
            .violations
            .iter()
            .any(|violation| matches!(violation, Violation::TeacherNotQualified { .. }))
    );
}

#[test]
fn distingue_pausas_reservas_y_exclusiones() {
    let calendar = calendar().with_reserved(vec![ReservedWindow::new(
        Weekday::Monday,
        at(15, 0),
        at(16, 40),
        "actividad institucional",
    )]);
    let blocks = calendar.pattern().schedule().blocks();

    assert!(blocks.iter().any(|block| block.kind() == BlockKind::Break));
    assert!(
        blocks
            .iter()
            .any(|block| block.kind() == BlockKind::EatingBreak)
    );
    assert_eq!(blocks.len(), 11);
    assert!(calendar.is_excluded(Weekday::Sunday));
    assert!(calendar.day(Weekday::Sunday).is_none());
    assert_eq!(calendar.active_weekdays().count(), 6);
    assert_eq!(calendar.reserved().len(), 1);
}
