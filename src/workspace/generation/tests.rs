use std::collections::BTreeMap;

use crate::institution::model::Section;
use crate::workspace::test_support::flow_workspace;
use crate::workspace::{
    ChangeAction, DataSourceKind, GroupGenerationOptions, ProvenanceKey, generate_groups,
    generate_sections,
};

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
