use crate::institution::model::Demand;
use crate::institution::plan::{SessionAssignment, WeeklyPlan};
use crate::temporal::Weekday;
use crate::workspace::generate_groups;
use crate::workspace::provenance::ProvenanceKey;
use crate::workspace::test_support::{at, flow_workspace};

#[test]
fn genera_grupos_balanceados_desde_la_demanda() {
    let workspace = flow_workspace();
    let (next, preview) = generate_groups(&workspace).unwrap();

    let groups: Vec<(&str, u32, &str)> = next
        .institution
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.students, group.shift.as_str()))
        .collect();
    assert_eq!(
        groups,
        vec![
            ("mate-A1-G1", 20, "Diurno"),
            ("mate-A1-G2", 20, "Diurno"),
            ("mate-A1-G3", 20, "Diurno"),
            ("prog-A1-G1", 13, "Diurno"),
            ("prog-A1-G2", 12, "Diurno"),
        ]
    );
    assert_eq!(preview.changes.len(), 5);
    assert!(preview.warnings.is_empty());
    assert!(
        next.provenance
            .get(&ProvenanceKey::entity("group", "mate-A1-G1"))
            .is_some()
    );

    let (again, preview) = generate_groups(&next).unwrap();
    assert_eq!(again.institution.groups, next.institution.groups);
    assert!(preview.changes.is_empty());
    assert!(!preview.warnings.is_empty());
}

#[test]
fn numera_por_materia_a_traves_de_turnos() {
    let mut workspace = flow_workspace();
    workspace
        .institution
        .demands
        .push(Demand::new("mate", 1, "Sabatino", 25));
    let (next, _) = generate_groups(&workspace).unwrap();

    let ids: Vec<&str> = next
        .institution
        .groups
        .iter()
        .map(|group| group.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "mate-A1-G1",
            "mate-A1-G2",
            "mate-A1-G3",
            "mate-A1-G4",
            "mate-A1-G5",
            "prog-A1-G1",
            "prog-A1-G2"
        ]
    );
    let sabatino: Vec<_> = next
        .institution
        .groups
        .iter()
        .filter(|group| group.shift == "Sabatino")
        .collect();
    assert_eq!(sabatino.len(), 2);
    assert_eq!(sabatino[0].students, 13);
    assert_eq!(sabatino[1].students, 12);
}

#[test]
fn conserva_docente_excepciones_y_plan_referenciado_al_regenerar() {
    let workspace = flow_workspace();
    let (mut next, _) = generate_groups(&workspace).unwrap();

    let first = next
        .institution
        .groups
        .iter_mut()
        .find(|group| group.id == "mate-A1-G1")
        .unwrap();
    first.teacher_id = Some("t1".into());
    first.allow_same_day_sessions = true;
    first.exception_reason = Some("excepción".into());

    next.plan = WeeklyPlan::new(vec![SessionAssignment::new(
        "mate-A1-G3",
        0,
        Weekday::Monday,
        at(8, 0),
        "a101",
        "t1",
    )]);

    // Reducir la demanda de 60 a 40 deja dos grupos.
    next.institution
        .demands
        .iter_mut()
        .find(|demand| demand.subject_id == "mate")
        .unwrap()
        .students = 30;

    let (updated, preview) = generate_groups(&next).unwrap();
    let mate_g1 = updated.institution.group("mate-A1-G1").unwrap();
    assert_eq!(mate_g1.students, 15);
    assert_eq!(mate_g1.teacher_id.as_deref(), Some("t1"));
    assert!(mate_g1.allow_same_day_sessions);
    assert_eq!(mate_g1.exception_reason.as_deref(), Some("excepción"));
    assert!(updated.institution.group("mate-A1-G2").is_some());
    assert!(updated.institution.group("mate-A1-G3").is_some());
    assert!(
        preview
            .changes
            .iter()
            .any(|change| change.action == crate::workspace::ChangeAction::Update)
    );
    assert!(
        preview
            .warnings
            .iter()
            .any(|warning| warning.contains("mate-A1-G3"))
    );
}

#[test]
fn elimina_grupos_generados_obsoletos_no_referenciados() {
    let workspace = flow_workspace();
    let (mut next, _) = generate_groups(&workspace).unwrap();
    next.institution
        .demands
        .iter_mut()
        .find(|demand| demand.subject_id == "mate")
        .unwrap()
        .students = 25;

    let (updated, preview) = generate_groups(&next).unwrap();
    let ids: Vec<&str> = updated
        .institution
        .groups
        .iter()
        .map(|group| group.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec!["mate-A1-G1", "mate-A1-G2", "prog-A1-G1", "prog-A1-G2"]
    );
    assert!(preview.changes.iter().any(|change| change.action
        == crate::workspace::ChangeAction::Remove
        && change.id == "mate-A1-G3"));
}

#[test]
fn rechaza_tamano_maximo_cero() {
    let mut workspace = flow_workspace();
    workspace.institution.max_group_size = 0;
    assert!(generate_groups(&workspace).is_err());
}

#[test]
fn ajusta_el_tamano_de_grupo_a_la_capacidad_de_aulas_compatibles() {
    use crate::institution::model::{Space, SpaceKind};
    let mut workspace = flow_workspace();
    workspace
        .institution
        .spaces
        .push(Space::new("lab-chico", "Lab chico", 8, SpaceKind::SalonComputo, None).unwrap());
    let (next, preview) = generate_groups(&workspace).unwrap();
    let prog_sizes: Vec<u32> = next
        .institution
        .groups
        .iter()
        .filter(|group| group.subject_id == "prog")
        .map(|group| group.students)
        .collect();
    assert_eq!(prog_sizes, vec![7, 6, 6, 6]);
    assert!(
        preview
            .warnings
            .iter()
            .any(|warning| warning.contains("capacidad máxima de aulas compatibles"))
    );
}
