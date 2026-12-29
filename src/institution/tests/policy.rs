use super::*;
use crate::temporal::Weekday;

fn institution_with_seven_periods(policy: SessionPolicy) -> Institution {
    Institution::builder(calendar())
        .session_policy(policy)
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat").unwrap())
        .cohort(Cohort::new("c1", "Cohorte").unwrap())
        .student_group(StudentGroup::new("g1", "c1", 30).unwrap())
        .space(Space::new("a101", "A101", 40, set(&["aula"]), None).unwrap())
        .teacher(Teacher::new("t1", "Docente", set(&["mat"]), None, None).unwrap())
        .section(
            Section::new(
                "s7",
                "mate",
                vec!["g1".into()],
                0,
                7,
                Some("t1".into()),
                set(&["aula"]),
            )
            .unwrap(),
        )
        .build()
        .unwrap()
}

fn custom_seven_policy(allow_break_crossing: bool) -> SessionPolicy {
    SessionPolicy {
        layout_rules: vec![SessionLayoutRule {
            weekly_periods: 7,
            layout: vec![4, 3],
        }],
        max_session_periods: 4,
        aligned_start_periods: vec![],
        allow_break_crossing,
        allow_eating_break_crossing: false,
        distinct_days_threshold: None,
    }
}

#[test]
fn politica_custom_habilita_carga_siete_y_sesiones_de_cuatro() {
    let institution = institution_with_seven_periods(custom_seven_policy(true));
    let layout = institution
        .section("s7")
        .unwrap()
        .session_layout_with(&institution.session_policy);
    assert_eq!(layout, Some(vec![4, 3]));

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("s7", 0, Weekday::Monday, at(8, 0), "a101", "t1"),
        SessionAssignment::new("s7", 1, Weekday::Monday, at(13, 0), "a101", "t1"),
    ]);
    let report = Validator::validate_plan(&institution, &plan);
    assert!(report.is_valid(), "{report:?}");
}

#[test]
fn politica_custom_puede_prohibir_cruzar_descansos() {
    let institution = institution_with_seven_periods(custom_seven_policy(false));
    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("s7", 0, Weekday::Monday, at(8, 0), "a101", "t1"),
        SessionAssignment::new("s7", 1, Weekday::Monday, at(13, 0), "a101", "t1"),
    ]);
    let report = Validator::validate_plan(&institution, &plan);

    assert!(!report.is_valid());
    assert!(report.violations.iter().any(|violation| matches!(
        violation,
        Violation::ForbiddenPause {
            kind: crate::temporal::BlockKind::Break,
            ..
        }
    )));
}

#[test]
fn politica_custom_puede_desactivar_alineacion_de_inicios() {
    let mut institution = base_institution();
    let mut policy = SessionPolicy::default();
    policy.aligned_start_periods.clear();
    institution.session_policy = policy;

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 50), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t1"),
    ]);
    let report = Validator::validate_plan(&institution, &plan);
    assert!(report.is_valid(), "{report:?}");
}
