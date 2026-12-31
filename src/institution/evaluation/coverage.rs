use std::collections::BTreeMap;

use crate::institution::model::Institution;
use crate::institution::validation::{ResolvedAssignment, UnplacedSession};

use super::ratio::ratio;

#[derive(Debug, Clone, PartialEq)]
pub struct GroupCoverage {
    pub group_id: String,
    pub subject_id: String,
    pub required_sessions: usize,
    pub scheduled_sessions: usize,
    pub unplaced_sessions: usize,
    pub required_periods: u32,
    pub scheduled_periods: u32,
    pub unplaced_periods: u32,
    pub completion_ratio: f32,
}

pub(super) fn group_coverage(
    institution: &Institution,
    resolved_assignments: &[ResolvedAssignment],
    unplaced: &[UnplacedSession],
) -> Vec<GroupCoverage> {
    let mut scheduled: BTreeMap<&str, (usize, u32)> = BTreeMap::new();
    let mut missing: BTreeMap<&str, (usize, u32)> = BTreeMap::new();

    for item in resolved_assignments {
        let entry = scheduled.entry(item.group_id.as_str()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += item.periods;
    }

    for item in unplaced {
        let entry = missing.entry(item.group_id.as_str()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += item.periods;
    }

    let policy = institution.session_policy();
    let mut coverage = Vec::new();

    for group in &institution.groups {
        let Some(layout) = group.session_layout_with(&policy) else {
            continue;
        };

        let required_sessions = layout.len();
        let required_periods = layout.iter().sum::<u32>();
        let (scheduled_sessions, scheduled_periods) = scheduled
            .get(group.id.as_str())
            .copied()
            .unwrap_or((0, 0));
        let (unplaced_sessions, unplaced_periods) =
            missing.get(group.id.as_str()).copied().unwrap_or((0, 0));

        coverage.push(GroupCoverage {
            group_id: group.id.clone(),
            subject_id: group.subject_id.clone(),
            required_sessions,
            scheduled_sessions,
            unplaced_sessions,
            required_periods,
            scheduled_periods,
            unplaced_periods,
            completion_ratio: ratio(scheduled_sessions as u32, required_sessions as u32),
        });
    }

    coverage
}
