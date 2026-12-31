use super::*;
use crate::institution::ModelError;
use crate::temporal::{BlockKind, DayPattern, ReservedWindow, WeekCalendar, Weekday};

#[test]
fn reporta_errores_de_integridad_del_modelo() {
    let mut institution = base_institution();
    institution.groups[0].subject_id = "nope".into();
    institution.groups[0].weekly_periods = 0;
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
            weekly_periods: 0,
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
        .group(Group::new("ghost", "nope", 1, "Diurno", 20, 2, None, SpaceKind::Aula).unwrap())
        .build();

    let errors = result.unwrap_err();

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownSubject { subject_id, .. } if subject_id == "nope"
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
        .subject(Subject::new("mate", "Matemática", "mat", 2, SpaceKind::Aula).unwrap())
        .space(Space::new("small", "Aula pequeña", 10, SpaceKind::Aula, None).unwrap())
        .teacher(Teacher::new("t1", "Docente", set(&["comp"]), None, None).unwrap())
        .group(
            Group::new(
                "g1",
                "mate",
                1,
                "Diurno",
                50,
                2,
                Some("t1".into()),
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .build()
        .expect("la configuración es estructuralmente válida");

    let plan = WeeklyPlan::new(vec![SessionAssignment::new(
        "g1",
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
