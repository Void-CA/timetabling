use std::collections::BTreeMap;

use crate::institution::model::Institution;
use crate::institution::validation::{ResolvedAssignment, UnplacedSession};

use super::ratio;

#[derive(Debug, Clone, PartialEq)]
pub struct SectionCoverage {
    pub section_id: String,
    pub subject_id: String,
    pub required_sessions: usize,
    pub scheduled_sessions: usize,
    pub unplaced_sessions: usize,
    pub required_periods: u32,
    pub scheduled_periods: u32,
    pub unplaced_periods: u32,
    pub completion_ratio: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DemandSummary {
    pub required_sessions: usize,
    pub scheduled_sessions: usize,
    pub unplaced_sessions: usize,
    pub required_periods: u32,
    pub scheduled_periods: u32,
    pub unplaced_periods: u32,
    pub completion_ratio: f32,
}

pub(super) fn section_coverage(
    institution: &Institution,
    resolved_assignments: &[ResolvedAssignment],
    unplaced: &[UnplacedSession],
) -> Vec<SectionCoverage> {
    let mut scheduled: BTreeMap<&str, (usize, u32)> = BTreeMap::new();
    let mut missing: BTreeMap<&str, (usize, u32)> = BTreeMap::new();

    for item in resolved_assignments {
        let entry = scheduled.entry(item.section_id.as_str()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += item.periods;
    }

    for item in unplaced {
        let entry = missing.entry(item.section_id.as_str()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += item.periods;
    }

    let mut coverage = Vec::new();

    for section in &institution.sections {
        let Some(layout) = section.session_layout_with(&institution.session_policy) else {
            continue;
        };

        let required_sessions = layout.len();
        let required_periods = layout.iter().sum::<u32>();
        let (scheduled_sessions, scheduled_periods) = scheduled
            .get(section.id.as_str())
            .copied()
            .unwrap_or((0, 0));
        let (unplaced_sessions, unplaced_periods) =
            missing.get(section.id.as_str()).copied().unwrap_or((0, 0));

        coverage.push(SectionCoverage {
            section_id: section.id.clone(),
            subject_id: section.subject_id.clone(),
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

pub(super) fn demand_summary(coverage: &[SectionCoverage]) -> DemandSummary {
    let mut summary = DemandSummary::default();

    for section in coverage {
        summary.required_sessions += section.required_sessions;
        summary.scheduled_sessions += section.scheduled_sessions;
        summary.unplaced_sessions += section.unplaced_sessions;
        summary.required_periods += section.required_periods;
        summary.scheduled_periods += section.scheduled_periods;
        summary.unplaced_periods += section.unplaced_periods;
    }

    summary.completion_ratio = ratio(
        summary.scheduled_sessions as u32,
        summary.required_sessions as u32,
    );
    summary
}
