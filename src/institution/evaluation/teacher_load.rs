use std::collections::BTreeMap;

use crate::institution::model::Institution;
use crate::institution::validation::ResolvedAssignment;

pub const RECOMMENDED_WEEKLY_PERIODS: u32 = 20;
pub const ALERT_AFTER_WEEKLY_PERIODS: u32 = 30;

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

pub(super) fn teacher_loads(
    institution: &Institution,
    resolved_assignments: &[ResolvedAssignment],
) -> Vec<TeacherLoad> {
    let mut loads: BTreeMap<&str, u32> = BTreeMap::new();

    for item in resolved_assignments {
        *loads.entry(item.teacher_id.as_str()).or_default() += item.periods;
    }

    let mut report: Vec<TeacherLoad> = institution
        .teachers
        .iter()
        .map(|teacher| {
            let periods = loads.get(teacher.id.as_str()).copied().unwrap_or(0);
            let status = if periods > ALERT_AFTER_WEEKLY_PERIODS {
                TeacherLoadStatus::Alert
            } else if periods > RECOMMENDED_WEEKLY_PERIODS {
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
