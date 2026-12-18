use std::ops::Range;

use super::activity::{Activity, SplitPolicy};
use super::day_layout::DayPlacementLayout;
use super::interruption::Interruption;
use crate::temporal::day::BlockKind;
use crate::temporal::time::{DTime, DTimeSpan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlacementLimits {
    window_capacities: Vec<DTimeSpan>,
    total_capacity: DTimeSpan,
    minimum_duration: DTimeSpan,
    minimum_chunk: DTimeSpan,
    interruptions: Vec<Interruption>,
}

impl PlacementLimits {
    pub(crate) fn window_capacities(&self) -> &[DTimeSpan] {
        &self.window_capacities
    }

    pub(crate) fn minimum_duration(&self) -> DTimeSpan {
        self.minimum_duration
    }

    pub(crate) fn minimum_chunk(&self) -> DTimeSpan {
        self.minimum_chunk
    }

    pub(crate) fn interruptions(&self) -> &[Interruption] {
        &self.interruptions
    }

    pub(crate) fn fits(&self, duration: DTimeSpan) -> bool {
        self.minimum_duration <= duration && duration <= self.total_capacity
    }
}

pub(crate) fn placement_limits(
    layout: &DayPlacementLayout,
    start: DTime,
    window_range: Range<usize>,
    activity: &Activity,
) -> Option<PlacementLimits> {
    let windows = layout.windows();

    if window_range.start >= window_range.end || window_range.end > windows.len() {
        return None;
    }

    if !windows[window_range.start].contains(start) {
        return None;
    }

    let (max_interruptions, breaks, eating_breaks, minimum_chunk) =
        split_policy_limits(activity.split_policy());

    let mut window_capacities = Vec::with_capacity(window_range.len());
    let first = windows[window_range.start].end() - start;

    if first < minimum_chunk {
        return None;
    }

    window_capacities.push(first);

    for window in &windows[window_range.start + 1..window_range.end] {
        let duration = window.duration();

        if duration < minimum_chunk {
            return None;
        }

        window_capacities.push(duration);
    }

    let crossed = layout.interruptions()[window_range.start..window_range.end - 1].to_vec();

    if crossed.len() as u32 > max_interruptions {
        return None;
    }

    let allowed = crossed.iter().all(|interruption| {
        interruption
            .blocks()
            .iter()
            .all(|block| interruption_allows_block(block.kind(), breaks, eating_breaks))
    });

    if !allowed {
        return None;
    }

    let total_capacity = window_capacities.iter().copied().sum();
    let minimum_duration = minimum_chunk * window_capacities.len() as u32;

    Some(PlacementLimits {
        window_capacities,
        total_capacity,
        minimum_duration,
        minimum_chunk,
        interruptions: crossed,
    })
}

fn split_policy_limits(policy: SplitPolicy) -> (u32, bool, bool, DTimeSpan) {
    match policy {
        SplitPolicy::Contiguous => (0, false, false, DTimeSpan::zero()),
        SplitPolicy::Split {
            max_interruptions,
            breaks,
            eating_breaks,
            minimum_chunk,
        } => (max_interruptions, breaks, eating_breaks, minimum_chunk),
    }
}

fn interruption_allows_block(kind: BlockKind, breaks: bool, eating_breaks: bool) -> bool {
    match kind {
        BlockKind::Break => breaks,
        BlockKind::EatingBreak => eating_breaks,
        BlockKind::Academic | BlockKind::Unavailable => false,
    }
}
