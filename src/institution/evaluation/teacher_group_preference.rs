use std::collections::{BTreeMap, BTreeSet};

use crate::institution::model::Institution;
use crate::institution::validation::ResolvedAssignment;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeacherGroupPreference {
    pub teacher_id: String,
    pub student_group_id: String,
    pub subject_ids: Vec<String>,
}

pub(super) fn teacher_group_preferences(
    institution: &Institution,
    resolved_assignments: &[ResolvedAssignment],
) -> Vec<TeacherGroupPreference> {
    let mut subjects_by_teacher_group: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();

    for item in resolved_assignments {
        let Some(section) = institution.section(&item.section_id) else {
            continue;
        };

        for group_id in &item.group_ids {
            subjects_by_teacher_group
                .entry((item.teacher_id.as_str(), group_id.as_str()))
                .or_default()
                .insert(section.subject_id.as_str());
        }
    }

    subjects_by_teacher_group
        .into_iter()
        .filter(|(_, subjects)| subjects.len() > 1)
        .map(
            |((teacher_id, group_id), subjects)| TeacherGroupPreference {
                teacher_id: teacher_id.to_string(),
                student_group_id: group_id.to_string(),
                subject_ids: subjects.into_iter().map(str::to_string).collect(),
            },
        )
        .collect()
}
