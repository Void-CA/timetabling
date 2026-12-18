use std::collections::{BTreeMap, BTreeSet};

use crate::institution::model::Institution;
use crate::institution::validation::ResolvedAssignment;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeacherLoadStatus {
    WithinRecommended,
    AboveRecommended,
    Alert,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeacherLoad {
    pub teacher_id: String,
    pub periods: u32,
    pub status: TeacherLoadStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeacherGroupPreference {
    pub teacher_id: String,
    pub student_group_id: String,
    pub subject_ids: Vec<String>,
}

pub(super) fn teacher_loads(
    institution: &Institution,
    resolved_assignments: &[ResolvedAssignment],
) -> Vec<TeacherLoad> {
    let mut loads: BTreeMap<&str, u32> = BTreeMap::new();

    for item in resolved_assignments {
        *loads.entry(item.teacher_id.as_str()).or_default() += item.periods;
    }

    let policy = institution.load_policy;
    let mut report: Vec<TeacherLoad> = institution
        .teachers
        .iter()
        .map(|teacher| {
            let periods = loads.get(teacher.id.as_str()).copied().unwrap_or(0);
            let status = if periods > policy.alert_after_weekly_periods {
                TeacherLoadStatus::Alert
            } else if periods > policy.recommended_weekly_periods {
                TeacherLoadStatus::AboveRecommended
            } else {
                TeacherLoadStatus::WithinRecommended
            };

            TeacherLoad {
                teacher_id: teacher.id.clone(),
                periods,
                status,
            }
        })
        .collect();

    report.sort_by(|left, right| left.teacher_id.cmp(&right.teacher_id));
    report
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
