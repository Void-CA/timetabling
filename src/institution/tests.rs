use std::collections::BTreeSet;

use super::*;
use crate::temporal::{
    DTime, DTimeSpan, DaySchedule, DayTemplate, ReservedWindow, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn ulsa_day() -> DaySchedule {
    DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![break_pause(20), eating_break_pause(80), break_pause(20)],
    )
    .unwrap()
    .build()
    .unwrap()
}

fn calendar() -> WeekCalendar {
    WeekCalendar::from_days(Weekday::ALL.into_iter().map(|day| (day, ulsa_day())))
}

fn base_institution() -> Institution {
    Institution::builder(calendar())
        .area(Area::new("comp", "Computación").unwrap())
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("prog", "Programación", "comp").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat").unwrap())
        .cohort(Cohort::new("igi-1", "IGI I año").unwrap())
        .student_group(StudentGroup::new("igi-1-a", "igi-1", 30).unwrap())
        .space(Space::new("a101", "A101", 40, set(&["aula", "proyector"]), None).unwrap())
        .space(Space::new("lab", "Laboratorio", 35, set(&["lab", "computo"]), None).unwrap())
        .teacher(Teacher::new("t1", "Ana", set(&["comp"]), None, None).unwrap())
        .teacher(Teacher::new("t2", "Luis", set(&["mat"]), None, None).unwrap())
        .section(
            Section::new(
                "mates-1",
                "mate",
                vec!["igi-1-a".into()],
                0,
                4,
                Some("t2".into()),
                set(&["aula"]),
            )
            .unwrap(),
        )
        .section(
            Section::new(
                "prog-1",
                "prog",
                vec!["igi-1-a".into()],
                2,
                3,
                None,
                set(&["lab", "computo"]),
            )
            .unwrap(),
        )
        .build()
        .unwrap()
}

fn valid_plan() -> WeeklyPlan {
    WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ])
}

fn has_violation(report: &ValidationReport, predicate: impl Fn(&Violation) -> bool) -> bool {
    report.violations.iter().any(predicate)
}

#[test]
fn valida_un_plan_semanal_completo() {
    let report = Validator::validate(&base_institution(), &valid_plan());

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn reporta_sesiones_sin_ubicar() {
    let plan = WeeklyPlan::new(valid_plan().assignments()[..2].to_vec());
    let report = Validator::validate(&base_institution(), &plan);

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
fn la_carga_se_deriva_en_sesiones() {
    assert_eq!(session_layout(1), Some(&[1][..]));
    assert_eq!(session_layout(2), Some(&[2][..]));
    assert_eq!(session_layout(3), Some(&[3][..]));
    assert_eq!(session_layout(4), Some(&[2, 2][..]));
    assert_eq!(session_layout(5), Some(&[3, 2][..]));
    assert_eq!(session_layout(6), Some(&[2, 2, 2][..]));
    assert_eq!(session_layout(7), None);
}

#[test]
fn rechaza_inicio_no_alineado_en_sesion_de_dos() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 50), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::UnalignedStart {
            section_id,
            session_index: 0,
            weekday: Weekday::Monday,
            start,
        } if section_id == "mates-1" && *start == at(8, 50)
    )));
}

#[test]
fn acepta_sesion_de_tres_en_el_layout_de_la_manana() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Wednesday, at(8, 50), "lab", "t1"),
    ]);
    let report = Validator::validate(&base_institution(), &plan);

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn rechaza_sesion_de_tres_que_cruza_el_almuerzo() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Wednesday, at(10, 0), "lab", "t1"),
    ]);
    let report = Validator::validate(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::ForbiddenPause {
            section_id,
            kind: crate::temporal::BlockKind::EatingBreak,
            ..
        } if section_id == "prog-1"
    )));
}

#[test]
fn rechaza_sesiones_de_carga_mayor_a_tres_en_el_mismo_dia() {
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Monday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate(&base_institution(), &plan);

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::SameDaySessions { section_id, weekday: Weekday::Monday }
            if section_id == "mates-1"
    )));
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
    let report = Validator::validate(&institution, &plan);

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
    let report = Validator::validate(&base_institution(), &plan);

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
    let report = Validator::validate(&institution, &plan);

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
    let report = Validator::validate(&base_institution(), &plan);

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

    let report = Validator::validate(&institution, &valid_plan());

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
    let report = Validator::validate(&institution, &plan);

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

    let report = Validator::validate(&institution, &valid_plan());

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

    let report = Validator::validate(&institution, &valid_plan());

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
    let report = Validator::validate(&base_institution(), &plan);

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

#[test]
fn reporta_errores_de_integridad_del_modelo() {
    let mut institution = base_institution();
    institution.sections[0].subject_id = "nope".into();
    institution.sections[0].weekly_periods = 7;
    institution.spaces[0].capacity = 0;

    let report = Validator::validate(&institution, &valid_plan());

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
fn valida_excepcion_de_sesiones_el_mismo_dia() {
    let mut institution = base_institution();
    institution
        .sections
        .iter_mut()
        .find(|section| section.id == "mates-1")
        .unwrap()
        .allow_same_day_sessions = true;

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Monday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate(&institution, &plan);

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn valida_override_de_seis_periodos_en_dos_sesiones_de_tres() {
    let mut institution = base_institution();
    let extra = Section::new(
        "ingles-1",
        "mate",
        vec!["igi-1-a".into()],
        0,
        6,
        Some("t2".into()),
        set(&["aula"]),
    )
    .unwrap()
    .with_session_layout_override(vec![3, 3])
    .with_exception_reason("excepción de sección");
    institution.sections.push(extra);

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
    let report = Validator::validate(&institution, &WeeklyPlan::new(assignments));

    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn rechaza_override_de_layout_de_sesiones_invalido() {
    let mut institution = base_institution();
    institution
        .sections
        .iter_mut()
        .find(|section| section.id == "mates-1")
        .unwrap()
        .session_layout_override = Some(vec![3, 2]);

    let errors = Validator::model(&institution);

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::InvalidSessionLayoutOverride {
            section_id,
            weekly_periods: 4,
            layout,
        } if section_id == "mates-1" && layout == &vec![3, 2]
    )));
    assert!(valid_session_layout_override(6, &[3, 3]));
    assert!(!valid_session_layout_override(6, &[3, 2]));
    assert!(!valid_session_layout_override(7, &[3, 4]));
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

    let report = Validator::validate(&institution, &valid_plan());

    assert!(has_violation(&report, |violation| matches!(
        violation,
        Violation::ReservedWindowOverlap {
            section_id,
            weekday: Weekday::Monday,
            purpose,
            ..
        } if section_id == "prog-1" && purpose == "actividades institucionales"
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

    let errors = Validator::model(&institution);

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
