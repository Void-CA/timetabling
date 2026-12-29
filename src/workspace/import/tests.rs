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

    let cohort_outcome = import_table(
        &workspace,
        &ImportOptions::new(
            ImportTarget::Cohorts,
            "csv",
            "id,name,study_plan_id,level,students\nc2,Cohorte 2,plan,1,64",
        ),
    );
    assert!(
        cohort_outcome.errors.is_empty(),
        "{:?}",
        cohort_outcome.errors
    );
    assert_eq!(cohort_outcome.changes.len(), 1);
    let cohort = cohort_outcome.workspace.institution.cohort("c2").unwrap();
    assert_eq!(cohort.students, Some(64));
    assert_eq!(cohort.level, Some(1));

    let bad_reference = import_table(
        &workspace,
        &ImportOptions::new(
            ImportTarget::Subjects,
            "csv",
            "id,name,area_id\nx,X,missing",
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

    let curriculum_outcome = import_table(
        &workspace,
        &ImportOptions::new(
            ImportTarget::Curriculum,
            "csv",
            "study_plan_id,level,subject_id,weekly_periods,required_tags,split_by_group\nplan,2,prog,4,lab|computo,true",
        ),
    );
    assert!(
        curriculum_outcome.errors.is_empty(),
        "{:?}",
        curriculum_outcome.errors
    );
    let imported = curriculum_outcome
        .workspace
        .institution
        .curriculum
        .iter()
        .find(|entry| {
            entry.study_plan_id == "plan" && entry.level == 2 && entry.subject_id == "prog"
        })
        .unwrap();
    assert_eq!(imported.weekly_periods, 4);
    assert!(imported.split_by_group);
    assert_eq!(
        imported.required_tags,
        ["lab", "computo"].into_iter().map(String::from).collect()
    );
}
