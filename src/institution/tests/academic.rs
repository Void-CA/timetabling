use super::*;

#[test]
fn construye_estructura_academica_generica() {
    let institution = Institution::builder(calendar())
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat").unwrap())
        .program(Program::new("prog", "Programa").unwrap())
        .study_plan(
            StudyPlan::new(
                "plan",
                "prog",
                "Plan genérico",
                vec!["Tramo 1".into(), "Semestre 2".into()],
            )
            .unwrap(),
        )
        .curriculum_entry(CurriculumEntry::new("plan", 1, "mate", 4, ["aula"], false))
        .curriculum_entry(CurriculumEntry::new("plan", 2, "mate", 2, ["aula"], true))
        .cohort(
            Cohort::new("c1", "Cohorte")
                .unwrap()
                .with_study_plan("plan", 1)
                .with_students(60),
        )
        .build()
        .unwrap();

    let plan = institution.study_plan("plan").unwrap();
    assert_eq!(plan.level_count(), 2);
    assert_eq!(plan.level_name(1), Some("Tramo 1"));
    assert_eq!(plan.level_name(2), Some("Semestre 2"));
    assert_eq!(plan.level_name(3), None);

    let level_one = institution.curriculum_entries("plan", 1);
    assert_eq!(level_one.len(), 1);
    assert_eq!(level_one[0].subject_id, "mate");
    assert!(!level_one[0].split_by_group);

    let level_two = institution.curriculum_entries("plan", 2);
    assert_eq!(level_two.len(), 1);
    assert!(level_two[0].split_by_group);

    let cohort = institution.cohort("c1").unwrap();
    assert_eq!(cohort.study_plan_id.as_deref(), Some("plan"));
    assert_eq!(cohort.level, Some(1));
    assert_eq!(cohort.students, Some(60));
}

#[test]
fn reporta_errores_de_estructura_academica() {
    let mut institution = base_institution();
    institution
        .programs
        .push(Program::new("p", "Programa").unwrap());
    institution
        .study_plans
        .push(StudyPlan::new("bad-plan", "missing-program", "Malo", vec!["".into()]).unwrap());
    institution
        .study_plans
        .push(StudyPlan::new("empty-plan", "p", "Vacío", vec![]).unwrap());
    institution
        .study_plans
        .push(StudyPlan::new("good-plan", "p", "Bueno", vec!["N1".into()]).unwrap());
    institution.curriculum.push(CurriculumEntry::new(
        "missing-plan",
        1,
        "mate",
        4,
        Vec::<String>::new(),
        false,
    ));
    institution.curriculum.push(CurriculumEntry::new(
        "good-plan",
        2,
        "mate",
        4,
        Vec::<String>::new(),
        false,
    ));
    institution.curriculum.push(CurriculumEntry::new(
        "good-plan",
        1,
        "nope",
        4,
        Vec::<String>::new(),
        false,
    ));
    institution.curriculum.push(CurriculumEntry::new(
        "good-plan",
        1,
        "mate",
        4,
        Vec::<String>::new(),
        false,
    ));
    institution.curriculum.push(CurriculumEntry::new(
        "good-plan",
        1,
        "mate",
        4,
        Vec::<String>::new(),
        false,
    ));
    institution.curriculum.push(CurriculumEntry::new(
        "good-plan",
        1,
        "prog",
        7,
        Vec::<String>::new(),
        false,
    ));

    institution.cohorts.push(
        Cohort::new("c-missing", "Cohorte")
            .unwrap()
            .with_study_plan("missing-plan", 1),
    );
    let mut incomplete = Cohort::new("c-incomplete", "Cohorte").unwrap();
    incomplete.study_plan_id = Some("good-plan".into());
    institution.cohorts.push(incomplete);
    institution.cohorts.push(
        Cohort::new("c-level", "Cohorte")
            .unwrap()
            .with_study_plan("good-plan", 3),
    );
    let mut zero = Cohort::new("c-zero", "Cohorte").unwrap();
    zero.students = Some(0);
    institution.cohorts.push(zero);

    let errors = Validator::validate_model(&institution);

    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnknownProgram { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::EmptyStudyPlanLevels { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::EmptyStudyPlanLevel { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnknownCurriculumPlan { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::InvalidCurriculumLevel { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnknownCurriculumSubject { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::DuplicateCurriculumEntry { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnsupportedCurriculumPeriods { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnknownCohortStudyPlan { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::IncompleteCohortPlan { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::InvalidCohortLevel { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::InvalidCohortStudents { .. }))
    );
}

#[test]
fn valida_invariantes_de_la_politica_de_sesiones() {
    let mut institution = base_institution();
    institution.session_policy.max_session_periods = 0;
    institution
        .session_policy
        .layout_rules
        .push(SessionLayoutRule {
            weekly_periods: 4,
            layout: vec![1, 1, 1, 1],
        });
    institution
        .session_policy
        .layout_rules
        .push(SessionLayoutRule {
            weekly_periods: 7,
            layout: vec![4, 4],
        });
    institution
        .session_policy
        .layout_rules
        .push(SessionLayoutRule {
            weekly_periods: 8,
            layout: vec![],
        });
    institution.session_policy.aligned_start_periods = vec![0];

    let errors = Validator::validate_model(&institution);

    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::InvalidSessionPolicy { .. }))
    );
}
