use super::*;
use crate::temporal::Weekday;

#[test]
fn la_carga_se_deriva_en_sesiones() {
    assert_eq!(session_layout(0), None);
    assert_eq!(session_layout(1), Some(vec![1]));
    assert_eq!(session_layout(2), Some(vec![2]));
    assert_eq!(session_layout(3), Some(vec![3]));
    assert_eq!(session_layout(4), Some(vec![2, 2]));
    assert_eq!(session_layout(5), Some(vec![3, 2]));
    assert_eq!(session_layout(6), Some(vec![3, 3]));
    assert_eq!(session_layout(7), Some(vec![3, 2, 2]));
}

#[test]
fn las_reglas_de_sesion_son_fijas_ulsa() {
    let policy = SessionPolicy::default();
    assert_eq!(policy.layout_for(8), Some(vec![3, 3, 2]));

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
    .unwrap();
    institution.groups.push(extra);
    let group = institution.group("ingles-1").unwrap();
    assert_eq!(group.session_layout(), Some(vec![3, 3]));
}

#[test]
fn rechaza_inicio_no_alineado_en_sesion_de_dos() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 50), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::UnalignedStart {
            group_id,
            session_index: 0,
            weekday: Weekday::Monday,
            start,
        } if group_id == "mates-1" && *start == at(8, 50)
    )));
}

#[test]
fn acepta_sesion_de_tres_en_el_layout_de_la_manana() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Wednesday, at(8, 50), "lab", "t1"),
    ]);
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn rechaza_sesion_de_tres_que_cruza_el_almuerzo() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Wednesday, at(10, 0), "lab", "t1"),
    ]);
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::ForbiddenPause {
            group_id,
            kind: crate::temporal::BlockKind::EatingBreak,
            ..
        } if group_id == "prog-1"
    )));
}

#[test]
fn rechaza_sesiones_de_carga_mayor_a_tres_en_el_mismo_dia() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Monday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::SameDaySessions { group_id, weekday: Weekday::Monday }
            if group_id == "mates-1"
    )));
}

#[test]
fn rechaza_override_de_layout_de_sesiones_invalido() {
    let mut institution = base_institution();
    institution
        .groups
        .iter_mut()
        .find(|group| group.id == "mates-1")
        .unwrap()
        .session_layout_override = Some(vec![3, 2]);

    let errors = Validator::validate_model(&institution);

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::InvalidSessionLayoutOverride {
            group_id,
            weekly_periods: 4,
            layout,
        } if group_id == "mates-1" && layout == &vec![3, 2]
    )));
    assert!(valid_session_layout_override(6, &[3, 3]));
    assert!(valid_session_layout_override(6, &[2, 2, 2]));
    assert!(valid_session_layout_override(7, &[3, 2, 2]));
    assert!(!valid_session_layout_override(6, &[3, 2]));
    assert!(!valid_session_layout_override(7, &[3, 4]));
}
