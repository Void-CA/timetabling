use super::*;

#[test]
fn construye_catalogo_con_materias_demanda_y_grupos() {
    let institution = Institution::builder(calendar())
        .offer_term(1)
        .max_group_size(25)
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat", 4, SpaceKind::Aula).unwrap())
        .demand(Demand::new("mate", 1, "Diurno", 58))
        .demand(Demand::new("mate", 1, "Sabatino", 20))
        .group(
            Group::new(
                "mate-A1-G1",
                "mate",
                1,
                "Diurno",
                29,
                4,
                None,
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .build()
        .unwrap();

    assert_eq!(institution.max_group_size, 25);
    assert_eq!(institution.offer_term, 1);
    assert_eq!(institution.subject("mate").unwrap().weekly_periods, 4);
    assert_eq!(
        institution.demand("mate", 1, "Diurno").unwrap().students,
        58
    );
    assert_eq!(
        institution.demand("mate", 1, "Sabatino").unwrap().students,
        20
    );
    assert!(institution.group("mate-A1-G1").is_some());
}

#[test]
fn construye_carrera_con_malla_y_prerrequisitos_validos() {
    let institution = Institution::builder(calendar())
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("fis", "Física").unwrap())
        .subject(Subject::new("mate-1", "Matemática I", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("mate-2", "Matemática II", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("fis-1", "Física I", "fis", 4, SpaceKind::Aula).unwrap())
        .program(Program::new("ime", "Ingeniería Electromecánica", "2026").unwrap())
        .curriculum_entry(CurriculumEntry::new(
            "ime",
            "mate-1",
            1,
            1,
            Vec::<String>::new(),
        ))
        .curriculum_entry(CurriculumEntry::new("ime", "mate-2", 1, 2, ["mate-1"]))
        .curriculum_entry(CurriculumEntry::new("ime", "fis-1", 1, 2, ["mate-1"]))
        .build()
        .unwrap();

    let program = institution.program("ime").unwrap();
    assert_eq!(program.plan_name, "2026");
    let entry = institution.curriculum_entry("ime", "mate-2").unwrap();
    assert_eq!(entry.year, 1);
    assert_eq!(entry.term, 2);
    assert_eq!(entry.prerequisites, vec!["mate-1".to_string()]);
    assert_eq!(institution.curriculum.len(), 3);
}

#[test]
fn reporta_errores_de_malla_y_prerrequisitos() {
    let errors = Institution::builder(calendar())
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("a", "A", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("b", "B", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("c", "C", "mat", 4, SpaceKind::Aula).unwrap())
        .program(Program::new("p", "Carrera", "").unwrap())
        .program(Program::new("q", "Carrera Q", "2026").unwrap())
        .curriculum_entry(CurriculumEntry::new("p", "a", 1, 1, ["a", "a", "ghost"]))
        .curriculum_entry(CurriculumEntry::new("p", "a", 1, 1, Vec::<String>::new()))
        .curriculum_entry(CurriculumEntry::new(
            "p",
            "missing",
            1,
            3,
            Vec::<String>::new(),
        ))
        .curriculum_entry(CurriculumEntry::new("p", "b", 5, 2, Vec::<String>::new()))
        .curriculum_entry(CurriculumEntry::new(
            "unknown-program",
            "b",
            1,
            1,
            Vec::<String>::new(),
        ))
        .curriculum_entry(CurriculumEntry::new("q", "b", 1, 1, ["c"]))
        .curriculum_entry(CurriculumEntry::new("q", "c", 2, 1, ["b"]))
        .build()
        .unwrap_err();

    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::EmptyProgramPlan { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::SelfPrerequisite { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::DuplicatePrerequisite { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnknownPrerequisite { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::DuplicateCurriculumEntry { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnknownCurriculumSubject { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::InvalidCurriculumTerm { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::UnknownCurriculumProgram { .. }))
    );
    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::PrerequisiteCycle { path, .. } if path == &vec!["b".to_string(), "c".to_string(), "b".to_string()]
    )));
}

#[test]
fn reporta_errores_de_materias_demanda_y_grupos() {
    let institution = Institution::builder(calendar())
        .offer_term(4)
        .max_group_size(0)
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("bad-subject", "Mala", "missing-area", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("zero-subject", "Cero", "mat", 0, SpaceKind::Aula).unwrap())
        .demand(Demand::new("missing-subject", 1, "Diurno", 20))
        .demand(Demand::new("bad-subject", 0, "", 20))
        .demand(Demand::new("bad-subject", 1, "Diurno", 0))
        .demand(Demand::new("bad-subject", 1, "Diurno", 10))
        .demand(Demand::new("bad-subject", 1, "Diurno", 5))
        .group(
            Group::new(
                "bad-group",
                "missing-subject",
                1,
                "Diurno",
                20,
                4,
                None,
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .group(
            Group::new(
                "zero-students",
                "bad-subject",
                1,
                "Diurno",
                0,
                4,
                None,
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .group(
            Group::new(
                "no-shift",
                "bad-subject",
                1,
                "",
                20,
                4,
                None,
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .group(
            Group::new(
                "bad-year",
                "bad-subject",
                6,
                "Diurno",
                20,
                4,
                None,
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .group(
            Group::new(
                "bad-teacher",
                "bad-subject",
                1,
                "Diurno",
                20,
                4,
                Some("ghost".into()),
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .build()
        .unwrap_err();

    let errors = institution;
    assert!(errors.contains(&ModelError::InvalidOfferTerm { offer_term: 4 }));
    assert!(errors.contains(&ModelError::InvalidMaxGroupSize));
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::UnknownArea { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::InvalidSubjectPeriods { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::UnknownDemandSubject { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::InvalidDemandYear { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::EmptyDemandShift { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::InvalidDemandStudents { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::DuplicateDemand { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::UnknownSubject { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::InvalidGroupStudents { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::EmptyGroupShift { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::InvalidGroupYear { .. }))
    );
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ModelError::UnknownTeacher { .. }))
    );
}
