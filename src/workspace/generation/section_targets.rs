use crate::institution::model::{CurriculumEntry, Institution, Section, StudentGroup};

pub(super) fn section_targets(
    cohort_id: &str,
    entry: &CurriculumEntry,
    groups: &[&StudentGroup],
    institution: &Institution,
) -> Vec<Section> {
    if entry.split_by_group {
        groups
            .iter()
            .enumerate()
            .map(|(index, group)| {
                let id = format!("{cohort_id}-{}-g{:02}", entry.subject_id, index + 1);
                build_section(&id, entry, vec![group.id.clone()], institution)
            })
            .collect()
    } else {
        let id = format!("{cohort_id}-{}", entry.subject_id);
        vec![build_section(
            &id,
            entry,
            groups.iter().map(|group| group.id.clone()).collect(),
            institution,
        )]
    }
}

pub(super) fn build_section(
    id: &str,
    entry: &CurriculumEntry,
    group_ids: Vec<String>,
    _institution: &Institution,
) -> Section {
    Section::new(
        id,
        entry.subject_id.clone(),
        group_ids,
        0,
        entry.weekly_periods,
        None,
        entry.required_tags.iter().cloned(),
    )
    .expect("las secciones generadas tienen grupos y materia")
}
