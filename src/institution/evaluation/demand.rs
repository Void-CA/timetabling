use super::coverage::SectionCoverage;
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
