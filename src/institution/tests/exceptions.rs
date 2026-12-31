use super::*;
use crate::temporal::{ReservedWindow, Weekday};

#[test]
fn valida_excepcion_de_sesiones_el_mismo_dia() {
    let mut institution = base_institution();
    institution
        .groups
        .iter_mut()
        .find(|group| group.id == "mates-1")
        .unwrap()
        .allow_same_day_sessions = true;

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Monday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate_plan(&institution, &plan);

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn valida_override_de_seis_periodos_en_dos_sesiones_de_tres() {
    let mut institution = base_institution();
    let extra = Group::new(
        "ingles-1",
        "mate",
        1,
        "Diurno",
        20,
        6,
        Some("t2".into()),
        SpaceKind::Aula,
    )
    .unwrap()
    .with_session_layout_override(vec![3, 3])
    .with_exception_reason("excepción de grupo");
    institution.groups.push(extra);

    let mut assignments = valid_plan().assignments().to_vec();
    assignments.push(SessionAssignment::new(
        "ingles-1",
        0,
        Weekday::Wednesday,
        at(8, 50),
        "a101",
        "t2",
    ));
    assignments.push(SessionAssignment::new(
        "ingles-1",
        1,
        Weekday::Thursday,
        at(13, 0),
        "a101",
        "t2",
    ));
    let report = Validator::validate_plan(&institution, &WeeklyPlan::new(assignments));

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn rechaza_sesion_en_bloque_reservado() {
    let mut institution = base_institution();
    institution.calendar = calendar().with_reserved(vec![ReservedWindow::new(
        Weekday::Monday,
        at(12, 0),
        at(16, 40),
        "actividades institucionales",
    )]);

    let report = Validator::validate_plan(&institution, &valid_plan());

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::ReservedWindowOverlap {
            group_id,
            weekday: Weekday::Monday,
            purpose,
            ..
        } if group_id == "prog-1" && purpose == "actividades institucionales"
    )));
    assert!(!report.is_valid());
}

#[test]
fn reporta_reservas_invalidas() {
    let mut institution = base_institution();
    institution.calendar = calendar().with_reserved(vec![ReservedWindow::new(
        Weekday::Wednesday,
        at(16, 0),
        at(15, 0),
        "",
    )]);

    let errors = Validator::validate_model(&institution);

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::InvalidReservedWindow {
            weekday: Weekday::Wednesday,
            ..
        }
    )));
    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::EmptyReservedPurpose {
            weekday: Weekday::Wednesday,
            ..
        }
    )));
}
