use super::*;

#[test]
fn construye_catalogo_con_materias_demanda_y_grupos() {
    let institution = Institution::builder(calendar())
        .max_group_size(25)
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat", 4, SpaceKind::Aula).unwrap())
        .demand(Demand::new("mate", "Diurno", 58))
        .demand(Demand::new("mate", "Sabatino", 20))
        .group(Group::new("mate-G1", "mate", "Diurno", 29, 4, None, SpaceKind::Aula).unwrap())
        .build()
        .unwrap();

    assert_eq!(institution.max_group_size, 25);
    assert_eq!(institution.subject("mate").unwrap().weekly_periods, 4);
    assert_eq!(institution.demand("mate", "Diurno").unwrap().students, 58);
    assert_eq!(institution.demand("mate", "Sabatino").unwrap().students, 20);
    assert!(institution.group("mate-G1").is_some());
}

#[test]
fn construye_carrera_con_malla_y_prerrequisitos_validos() {
    let institution = Institution::builder(calendar())
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("fis", "Física").unwrap())
        .subject(Subject::new("mate-1", "Matemática I", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("mate-2", "Matemática II", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("fis-1", "Física I", "fis", 4, SpaceKind::Aula).unwrap())
        .program(
            Program::new(
                "ime",
                "Ingeniería Electromecánica",
                "2026",
                "Cuatrimestre",
                12,
            )
            .unwrap(),
        )
        .curriculum_entry(CurriculumEntry::new(
            "ime",
            "mate-1",
            1,
            Vec::<String>::new(),
        ))
        .curriculum_entry(CurriculumEntry::new("ime", "mate-2", 2, ["mate-1"]))
        .curriculum_entry(CurriculumEntry::new("ime", "fis-1", 2, ["mate-1"]))
        .build()
        .unwrap();

    let program = institution.program("ime").unwrap();
    assert_eq!(program.plan_name, "2026");
    assert_eq!(program.term_count, 12);
    assert_eq!(
        institution
            .curriculum_entry("ime", "mate-2")
            .unwrap()
            .prerequisites,
        vec!["mate-1".to_string()]
    );
    assert_eq!(institution.curriculum.len(), 3);
}

#[test]
fn reporta_errores_de_malla_y_prerrequisitos() {
    let errors = Institution::builder(calendar())
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("a", "A", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("b", "B", "mat", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("c", "C", "mat", 4, SpaceKind::Aula).unwrap())
        .program(Program::new("p", "Carrera", "", "Cuatrimestre", 0).unwrap())
        .program(Program::new("q", "Carrera Q", "2026", "Cuatrimestre", 2).unwrap())
        .curriculum_entry(CurriculumEntry::new("p", "a", 1, ["a", "a", "ghost"]))
        .curriculum_entry(CurriculumEntry::new("p", "a", 1, Vec::<String>::new()))
        .curriculum_entry(CurriculumEntry::new(
            "p",
            "missing",
            3,
            Vec::<String>::new(),
        ))
        .curriculum_entry(CurriculumEntry::new(
            "unknown-program",
            "b",
            1,
            Vec::<String>::new(),
        ))
        .curriculum_entry(CurriculumEntry::new("q", "b", 1, ["c"]))
        .curriculum_entry(CurriculumEntry::new("q", "c", 2, ["b"]))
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
            .any(|error| matches!(error, ModelError::InvalidProgramTermCount { .. }))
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
            .any(|error| matches!(error, ModelError::InvalidCurriculumLevel { .. }))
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
        .max_group_size(0)
        .area(Area::new("mat", "Matemática").unwrap())
        .subject(Subject::new("bad-subject", "Mala", "missing-area", 4, SpaceKind::Aula).unwrap())
        .subject(Subject::new("zero-subject", "Cero", "mat", 0, SpaceKind::Aula).unwrap())
        .demand(Demand::new("missing-subject", "Diurno", 20))
        .demand(Demand::new("bad-subject", "", 20))
        .demand(Demand::new("bad-subject", "Diurno", 0))
        .demand(Demand::new("bad-subject", "Diurno", 10))
        .group(
            Group::new(
                "bad-group",
                "missing-subject",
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
                "Diurno",
                0,
                4,
                None,
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .group(Group::new("no-shift", "bad-subject", "", 20, 4, None, SpaceKind::Aula).unwrap())
        .group(
            Group::new(
                "bad-teacher",
                "bad-subject",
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
            .any(|e| matches!(e, ModelError::UnknownTeacher { .. }))
    );
}
