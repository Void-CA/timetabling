use super::coverage::GroupCoverage;
use super::ratio::ratio;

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

pub(super) fn demand_summary(coverage: &[GroupCoverage]) -> DemandSummary {
    let mut summary = DemandSummary::default();

    for group in coverage {
        summary.required_sessions += group.required_sessions;
        summary.scheduled_sessions += group.scheduled_sessions;
        summary.unplaced_sessions += group.unplaced_sessions;
        summary.required_periods += group.required_periods;
        summary.scheduled_periods += group.scheduled_periods;
        summary.unplaced_periods += group.unplaced_periods;
    }

    summary.completion_ratio = ratio(
        summary.scheduled_sessions as u32,
        summary.required_sessions as u32,
    );
    summary
}
