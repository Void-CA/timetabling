use crate::institution::model::SpaceKind;
use crate::workspace::test_support::flow_workspace;
use crate::workspace::{
    ChangeAction, ConfidenceLevel, DataSourceKind, ImportOptions, ImportTarget, ProvenanceKey,
    import_table,
};

#[test]
fn importa_tabla_con_preview_provenance_y_errores() {
    let mut workspace = flow_workspace();
    let options = ImportOptions::new(
        ImportTarget::Areas,
        "csv",
        "id,name\nmat,Matemática Aplicada\ndis,Diseño",
    )
    .with_source_reference("planilla 2027");

    let outcome = import_table(&workspace, &options);
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
    assert_eq!(outcome.changes.len(), 2);
    assert_eq!(
        outcome
            .changes
            .iter()
            .filter(|change| change.action == ChangeAction::Update)
            .count(),
        1
    );
    assert_eq!(
        outcome
            .changes
            .iter()
            .filter(|change| change.action == ChangeAction::Create)
            .count(),
        1
    );
    assert_eq!(
        outcome.workspace.institution.area("mat").unwrap().name,
        "Matemática Aplicada"
    );
    assert!(outcome.workspace.institution.area("dis").is_some());
    let provenance = outcome
        .workspace
        .provenance
        .get(&ProvenanceKey::entity("area", "dis"))
        .unwrap();
    assert_eq!(
        provenance.source.kind,
        DataSourceKind::InstitutionalDocument
    );
    assert_eq!(
        provenance.source.reference.as_deref(),
        Some("planilla 2027")
    );
    assert_eq!(provenance.confidence, ConfidenceLevel::High);
    assert_eq!(
        workspace.institution.area("mat").unwrap().name,
        "Matemática"
    );
    assert!(workspace.institution.area("dis").is_none());

    workspace = outcome.workspace;

    let demand_outcome = import_table(
        &workspace,
        &ImportOptions::new(
            ImportTarget::Demands,
            "csv",
            "subject_id,year,shift,students\nmate,1,Sabatino,18",
        ),
    );
    assert!(
        demand_outcome.errors.is_empty(),
        "{:?}",
        demand_outcome.errors
    );
    assert_eq!(demand_outcome.changes.len(), 1);
    assert_eq!(
        demand_outcome
            .workspace
            .institution
            .demand("mate", 1, "Sabatino")
            .unwrap()
            .students,
        18
    );

    let subject_outcome = import_table(
        &workspace,
        &ImportOptions::new(
            ImportTarget::Subjects,
            "csv",
            "id,name,area_id,weekly_periods,required_kind\nmate,Matemática,mat,5,Salón de Cómputo",
        ),
    );
    assert!(
        subject_outcome.errors.is_empty(),
        "{:?}",
        subject_outcome.errors
    );
    let subject = subject_outcome
        .workspace
        .institution
        .subject("mate")
        .unwrap();
    assert_eq!(subject.weekly_periods, 5);
    assert_eq!(subject.required_kind, SpaceKind::SalonComputo);

    let bad_reference = import_table(
        &workspace,
        &ImportOptions::new(
            ImportTarget::Subjects,
            "csv",
            "id,name,area_id,weekly_periods\nx,X,missing,4",
        ),
    );
    assert!(!bad_reference.errors.is_empty());
    assert_eq!(bad_reference.workspace, workspace);

    let malformed = import_table(
        &workspace,
        &ImportOptions::new(ImportTarget::Areas, "csv", "id,name\nmat"),
    );
    assert!(!malformed.errors.is_empty());
    assert_eq!(malformed.errors[0].row, Some(2));
    assert_eq!(malformed.workspace, workspace);

    let tsv = import_table(
        &workspace,
        &ImportOptions::new(ImportTarget::Areas, "auto", "id\tname\nmi\tMi Área"),
    );
    assert!(tsv.errors.is_empty(), "{:?}", tsv.errors);
    assert!(tsv.changes.iter().any(|change| change.id == "mi"));
}
