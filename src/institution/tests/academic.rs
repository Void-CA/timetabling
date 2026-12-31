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
        .group(Group::new("bad-group", "missing-subject", "Diurno", 20, 4, None, SpaceKind::Aula).unwrap())
        .group(Group::new("zero-students", "bad-subject", "Diurno", 0, 4, None, SpaceKind::Aula).unwrap())
        .group(Group::new("no-shift", "bad-subject", "", 20, 4, None, SpaceKind::Aula).unwrap())
        .group(Group::new("bad-teacher", "bad-subject", "Diurno", 20, 4, Some("ghost".into()), SpaceKind::Aula).unwrap())
        .build()
        .unwrap_err();

    let errors = institution;
    assert!(errors.contains(&ModelError::InvalidMaxGroupSize));
    assert!(errors.iter().any(|e| matches!(e, ModelError::UnknownArea { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::InvalidSubjectPeriods { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::UnknownDemandSubject { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::EmptyDemandShift { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::InvalidDemandStudents { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::DuplicateDemand { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::UnknownSubject { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::InvalidGroupStudents { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::EmptyGroupShift { .. })));
    assert!(errors.iter().any(|e| matches!(e, ModelError::UnknownTeacher { .. })));
}
