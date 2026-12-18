use std::collections::{BTreeMap, BTreeSet};

use crate::institution::model::{Institution, Section};
use crate::institution::plan::WeeklyPlan;

use super::violation::{UnplacedSession, Violation};

pub(super) fn collect_unplaced(
    institution: &Institution,
    plan: &WeeklyPlan,
    violations: &mut Vec<Violation>,
) -> Vec<UnplacedSession> {
    let sections: BTreeMap<&str, &Section> = institution
        .sections
        .iter()
        .map(|section| (section.id.as_str(), section))
        .collect();

    let mut assigned: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();

    for assignment in plan.assignments() {
        let Some(section) = sections.get(assignment.section_id.as_str()) else {
            violations.push(Violation::UnknownSection {
                section_id: assignment.section_id.clone(),
            });
            continue;
        };

        let Some(layout) = section.session_layout_with(&institution.session_policy) else {
            continue;
        };

        if assignment.session_index >= layout.len() {
            violations.push(Violation::InvalidSessionIndex {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                session_count: layout.len(),
            });
            continue;
        }

        if !assigned
            .entry(section.id.as_str())
            .or_default()
            .insert(assignment.session_index)
        {
            violations.push(Violation::DuplicateSession {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
            });
        }
    }

    let mut unplaced = Vec::new();

    for section in &institution.sections {
        let Some(layout) = section.session_layout_with(&institution.session_policy) else {
            continue;
        };

        let placed = assigned.get(section.id.as_str());

        for (session_index, periods) in layout.iter().enumerate() {
            if !placed.is_some_and(|indices| indices.contains(&session_index)) {
                unplaced.push(UnplacedSession {
                    section_id: section.id.clone(),
                    session_index,
                    periods: *periods,
                });
            }
        }
    }

    unplaced
}
