use std::collections::{BTreeMap, BTreeSet};

use crate::institution::model::{Group, Institution};
use crate::institution::plan::WeeklyPlan;

use super::violation::{UnplacedSession, Violation};

pub(super) fn collect_unplaced(
    institution: &Institution,
    plan: &WeeklyPlan,
    violations: &mut Vec<Violation>,
) -> Vec<UnplacedSession> {
    let groups: BTreeMap<&str, &Group> = institution
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group))
        .collect();
    let policy = institution.session_policy();

    let mut assigned: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();

    for assignment in plan.assignments() {
        let Some(group) = groups.get(assignment.group_id.as_str()) else {
            violations.push(Violation::UnknownGroup {
                group_id: assignment.group_id.clone(),
            });
            continue;
        };

        let Some(layout) = group.session_layout_with(&policy) else {
            continue;
        };

        if assignment.session_index >= layout.len() {
            violations.push(Violation::InvalidSessionIndex {
                group_id: group.id.clone(),
                session_index: assignment.session_index,
                session_count: layout.len(),
            });
            continue;
        }

        if !assigned
            .entry(group.id.as_str())
            .or_default()
            .insert(assignment.session_index)
        {
            violations.push(Violation::DuplicateSession {
                group_id: group.id.clone(),
                session_index: assignment.session_index,
            });
        }
    }

    let mut unplaced = Vec::new();

    for group in &institution.groups {
        let Some(layout) = group.session_layout_with(&policy) else {
            continue;
        };

        let placed = assigned.get(group.id.as_str());

        for (session_index, periods) in layout.iter().enumerate() {
            if !placed.is_some_and(|indices| indices.contains(&session_index)) {
                unplaced.push(UnplacedSession {
                    group_id: group.id.clone(),
                    session_index,
                    periods: *periods,
                });
            }
        }
    }

    unplaced
}
