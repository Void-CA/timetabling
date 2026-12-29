use super::*;
use crate::temporal::Weekday;

#[test]
fn valida_un_plan_semanal_completo() {
    let report = Validator::validate_plan(&base_institution(), &valid_plan());

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn reporta_sesiones_sin_ubicar() {
    let plan = WeeklyPlan::new(valid_plan().assignments()[..2].to_vec());
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert_eq!(
        report.unplaced,
        vec![UnplacedSession {
            section_id: "prog-1".into(),
            session_index: 0,
            periods: 3,
        }]
    );
    assert!(!report.is_valid());
}

#[test]
fn detecta_solape_de_espacio_y_de_grupo() {
    let mut institution = base_institution();
    institution.spaces.push(Space {
        id: "shared".into(),
        name: "Compartida".into(),
        capacity: 40,
        tags: set(&["aula", "lab", "computo"]),
        availability: None,
    });

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "shared", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "shared", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(8, 0), "shared", "t1"),
    ]);
    let report = Validator::validate_plan(&institution, &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::Space(space),
            ..
        } if space == "shared"
    )));
    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::StudentGroup(group),
            ..
        } if group == "igi-1-a"
    )));
    assert!(!has_violation(&report, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::Teacher(_),
            ..
        }
    )));
}

#[test]
fn detecta_solape_de_docente() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(8, 0), "lab", "t2"),
    ]);
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::Teacher(teacher),
            ..
        } if teacher == "t2"
    )));
}

#[test]
fn rechaza_espacio_sin_capacidad_o_tags() {
    let mut institution = base_institution();
    institution.spaces.push(Space {
        id: "small".into(),
        name: "Pequeña".into(),
        capacity: 20,
        tags: set(&["aula"]),
        availability: None,
    });

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "small", "t1"),
    ]);
    let report = Validator::validate_plan(&institution, &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::SpaceTooSmall {
            section_id,
            enrollment: 32,
            capacity: 20,
            ..
        } if section_id == "prog-1"
    )));
    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::MissingRequiredTag { tag, .. } if tag == "lab"
    )));
    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::MissingRequiredTag { tag, .. } if tag == "computo"
    )));
}

#[test]
fn rechaza_docente_no_habilitado() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t2"),
    ]);
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::TeacherNotQualified {
            teacher_id,
            subject_id,
            area_id,
        } if teacher_id == "t2" && subject_id == "prog" && area_id == "comp"
    )));
}

#[test]
fn rechaza_docente_fijo_incorrecto_y_docente_inconsistente() {
    let mut institution = base_institution();
    institution
        .sections
        .iter_mut()
        .find(|section| section.id == "mates-1")
        .unwrap()
        .teacher_id = Some("t1".into());

    let report = Validator::validate_plan(&institution, &valid_plan());

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::FixedTeacherMismatch {
            section_id,
            expected,
            actual,
            ..
        } if section_id == "mates-1" && expected == "t1" && actual == "t2"
    )));

    let mut institution = base_institution();
    institution
        .teachers
        .iter_mut()
        .find(|teacher| teacher.id == "t1")
        .unwrap()
        .areas
        .insert("mat".into());
    institution
        .sections
        .iter_mut()
        .find(|section| section.id == "mates-1")
        .unwrap()
        .teacher_id = None;

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t1"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate_plan(&institution, &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::TeacherInconsistent { section_id, first, second }
            if section_id == "mates-1" && first == "t2" && second == "t1"
    )));
}

#[test]
fn valida_disponibilidad_de_docente_y_espacio() {
    let mut institution = base_institution();
    institution
        .teachers
        .iter_mut()
        .find(|teacher| teacher.id == "t1")
        .unwrap()
        .availability = Some(vec![AvailabilityWindow {
        weekday: Weekday::Monday,
        start: at(8, 0),
        end: at(12, 0),
    }]);
    institution
        .spaces
        .iter_mut()
        .find(|space| space.id == "lab")
        .unwrap()
        .availability = Some(vec![AvailabilityWindow {
        weekday: Weekday::Wednesday,
        start: at(8, 0),
        end: at(17, 0),
    }]);

    let report = Validator::validate_plan(&institution, &valid_plan());

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::TeacherUnavailable { teacher_id, .. } if teacher_id == "t1"
    )));
    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::SpaceUnavailable { space_id, .. } if space_id == "lab"
    )));
}

#[test]
fn aplica_tope_duro_de_carga_docente() {
    let mut institution = base_institution();
    institution
        .teachers
        .iter_mut()
        .find(|teacher| teacher.id == "t2")
        .unwrap()
        .max_weekly_periods = Some(3);

    let report = Validator::validate_plan(&institution, &valid_plan());

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::TeacherLoadExceeded {
            teacher_id,
            periods: 4,
            limit: 3,
        } if teacher_id == "t2"
    )));
}

#[test]
fn rechaza_asignaciones_invalidas_o_duplicadas() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("ghost", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 9, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
    ]);
    let report = Validator::validate_plan(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::UnknownSection { section_id } if section_id == "ghost"
    )));
    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::InvalidSessionIndex {
            section_id,
            session_index: 9,
            session_count: 2,
        } if section_id == "mates-1"
    )));
    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::DuplicateSession {
            section_id,
            session_index: 0,
        } if section_id == "mates-1"
    )));
    assert_eq!(report.unplaced.len(), 2);
}
