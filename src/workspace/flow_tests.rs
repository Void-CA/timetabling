use std::collections::BTreeMap;

use super::*;
use crate::institution::model::{
    Area, Cohort, CurriculumEntry, Institution, Program, Section, Space, StudyPlan, Subject,
    Teacher,
};
use crate::institution::plan::WeeklyPlan;
use crate::temporal::{
    DTime, DTimeSpan, DayPattern, DayTemplate, WeekCalendar, Weekday, break_pause,
    eating_break_pause,
};

fn at(hour: u8, minutes: u8) -> DTime {
    DTime::new(hour, minutes, 0).unwrap()
}

fn calendar_week() -> WeekCalendar {
    let template = DayTemplate::new(
        at(8, 0),
        at(16, 40),
        DTimeSpan::from_minutes(50),
        2,
        vec![break_pause(20), eating_break_pause(80), break_pause(20)],
    )
    .unwrap();
    let pattern = DayPattern::new(template).unwrap();
    WeekCalendar::new(
        pattern,
        [Weekday::Friday, Weekday::Saturday, Weekday::Sunday],
    )
}

fn flow_workspace() -> Workspace {
    let institution = Institution::builder(calendar_week())
        .area(Area::new("mat", "Matemática").unwrap())
        .area(Area::new("comp", "Computación").unwrap())
        .subject(Subject::new("mate", "Matemática", "mat").unwrap())
        .subject(Subject::new("prog", "Programación", "comp").unwrap())
        .program(Program::new("prog-igi", "Programa").unwrap())
        .study_plan(
            StudyPlan::new(
                "plan",
                "prog-igi",
                "Plan",
                vec!["Nivel 1".into(), "Nivel 2".into()],
            )
            .unwrap(),
        )
        .curriculum_entry(CurriculumEntry::new("plan", 1, "mate", 4, ["aula"], false))
        .curriculum_entry(CurriculumEntry::new("plan", 1, "prog", 3, ["lab"], true))
        .curriculum_entry(CurriculumEntry::new("plan", 2, "mate", 2, ["aula"], false))
        .cohort(
            Cohort::new("c1", "Cohorte 1")
                .unwrap()
                .with_study_plan("plan", 1)
                .with_students(125),
        )
        .space(Space::new("a101", "A101", 40, ["aula"], None).unwrap())
        .teacher(Teacher::new("t1", "Docente", ["mat", "comp"], None, None).unwrap())
        .build()
        .unwrap();

    Workspace::new("test", "Test", institution, WeeklyPlan::default())
}

#[test]
fn genera_grupos_balanceados_con_ids_estables_y_preview() {
    let workspace = flow_workspace();
    let options = GroupGenerationOptions {
        max_group_size: 30,
        group_counts: BTreeMap::new(),
    };

    let (candidate, preview) = generate_groups(&workspace, &options).unwrap();

    assert_eq!(preview.changes.len(), 5);
    assert!(preview
        .changes
        .iter()
        .all(|change| change.action == ChangeAction::Create && change.entity == "student_group"));
    let groups: Vec<(String, u32)> = candidate
        .institution
        .groups_for_cohort("c1")
        .into_iter()
        .map(|group| (group.id.clone(), group.size))
        .collect();
    assert_eq!(
        groups,
        vec![
            ("c1-g01".to_string(), 25),
            ("c1-g02".to_string(), 25),
            ("c1-g03".to_string(), 25),
            ("c1-g04".to_string(), 25),
            ("c1-g05".to_string(), 25),
        ]
    );
    assert!(
        candidate
            .provenance
            .get(&ProvenanceKey::entity("student_group", "c1-g01"))
            .is_some()
    );
    assert_eq!(workspace.institution.student_groups.len(), 0);

    let (again, preview_again) = generate_groups(&candidate, &options).unwrap();
    assert!(preview_again.changes.is_empty());
    assert!(
        preview_again
            .warnings
            .iter()
            .any(|warning| warning.contains("No hay cambios"))
    );
    assert_eq!(
        again.institution.student_groups,
        candidate.institution.student_groups
    );

    let resized = generate_groups(
        &candidate,
        &GroupGenerationOptions {
            max_group_size: 40,
            group_counts: BTreeMap::new(),
        },
    )
    .unwrap();
    let sizes: Vec<u32> = resized
        .0
        .institution
        .groups_for_cohort("c1")
        .into_iter()
        .map(|group| group.size)
        .collect();
    assert_eq!(sizes, vec![32, 31, 31, 31]);
    assert_eq!(
        resized
            .1
            .changes
            .iter()
            .filter(|change| change.action == ChangeAction::Update)
            .count(),
        4
    );
    assert_eq!(
        resized
            .1
            .changes
            .iter()
            .filter(|change| change.action == ChangeAction::Remove)
            .count(),
        1
    );
    assert!(
        resized
            .0
            .provenance
            .get(&ProvenanceKey::entity("student_group", "c1-g05"))
            .is_none()
    );

    let two = generate_groups(
        &candidate,
        &GroupGenerationOptions {
            max_group_size: 30,
            group_counts: BTreeMap::from([("c1".to_string(), 2)]),
        },
    )
    .unwrap();
    let sizes: Vec<u32> = two
        .0
        .institution
        .groups_for_cohort("c1")
        .into_iter()
        .map(|group| group.size)
        .collect();
    assert_eq!(sizes, vec![63, 62]);
}

#[test]
fn generacion_de_grupos_no_elimina_referenciados() {
    let workspace = flow_workspace();
    let (with_two, _) = generate_groups(
        &workspace,
        &GroupGenerationOptions {
            max_group_size: 30,
            group_counts: BTreeMap::from([("c1".to_string(), 2)]),
        },
    )
    .unwrap();

    let mut with_section = with_two.clone();
    with_section.institution.sections.push(
        Section::new(
            "manual",
            "mate",
            vec!["c1-g02".into()],
            0,
            4,
            None,
            ["aula"],
        )
        .unwrap(),
    );

    let (result, preview) = generate_groups(
        &with_section,
        &GroupGenerationOptions {
            max_group_size: 125,
            group_counts: BTreeMap::new(),
        },
    )
    .unwrap();

    assert!(preview.changes.is_empty());
    assert!(
        preview
            .warnings
            .iter()
            .any(|warning| warning.contains("c1-g02") && warning.contains("referenciado"))
    );
    assert_eq!(
        result.institution.student_groups,
        with_section.institution.student_groups
    );
}

#[test]
fn genera_secciones_desde_plan_con_grupos_y_split() {
    let workspace = flow_workspace();
    let (with_groups, _) = generate_groups(
        &workspace,
        &GroupGenerationOptions {
            max_group_size: 30,
            group_counts: BTreeMap::from([("c1".to_string(), 2)]),
        },
    )
    .unwrap();

    let (sections, preview) = generate_sections(&with_groups).unwrap();
    assert_eq!(preview.changes.len(), 3);

    let mate = sections.institution.section("c1-mate").unwrap();
    assert_eq!(
        mate.student_group_ids,
        vec!["c1-g01".to_string(), "c1-g02".to_string()]
    );
    assert_eq!(mate.weekly_periods, 4);
    assert_eq!(
        mate.required_tags,
        ["aula"].into_iter().map(String::from).collect()
    );

    let prog_one = sections.institution.section("c1-prog-g01").unwrap();
    assert_eq!(prog_one.student_group_ids, vec!["c1-g01".to_string()]);
    assert!(sections.institution.section("c1-prog-g02").is_some());
    assert_eq!(sections.institution.sections.len(), 3);

    let provenance = sections
        .provenance
        .get(&ProvenanceKey::entity("section", "c1-mate"))
        .unwrap();
    assert_eq!(provenance.source.kind, DataSourceKind::Inference);

    let mut edited = sections.clone();
    {
        let mate = edited
            .institution
            .sections
            .iter_mut()
            .find(|section| section.id == "c1-mate")
            .unwrap();
        mate.teacher_id = Some("t1".into());
        mate.irregular_students = 2;
        mate.allow_same_day_sessions = true;
    }
    let (same, preview_same) = generate_sections(&edited).unwrap();
    assert!(preview_same.changes.is_empty());
    assert_eq!(same.institution.sections, edited.institution.sections);

    let mut changed_curriculum = edited.clone();
    let entry = changed_curriculum
        .institution
        .curriculum
        .iter_mut()
        .find(|entry| {
            entry.study_plan_id == "plan" && entry.level == 1 && entry.subject_id == "mate"
        })
        .unwrap();
    entry.weekly_periods = 6;

    let (updated, preview_updated) = generate_sections(&changed_curriculum).unwrap();
    assert!(
        preview_updated
            .changes
            .iter()
            .any(|change| change.action == ChangeAction::Update && change.id == "c1-mate")
    );
    let updated_mate = updated.institution.section("c1-mate").unwrap();
    assert_eq!(updated_mate.weekly_periods, 6);
    assert_eq!(updated_mate.teacher_id.as_deref(), Some("t1"));
    assert_eq!(updated_mate.irregular_students, 2);
    assert!(updated_mate.allow_same_day_sessions);
}

#[test]
fn generate_sections_advierte_cohorte_sin_grupos() {
    let workspace = flow_workspace();
    let (result, preview) = generate_sections(&workspace).unwrap();
    assert!(preview.changes.is_empty());
    assert!(
        preview
            .warnings
            .iter()
            .any(|warning| warning.contains("no tiene grupos"))
    );
    assert_eq!(result.institution.sections, workspace.institution.sections);
}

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
