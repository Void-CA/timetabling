use std::ops::Range;

use crate::activity::{Activity, SplitPolicy};
use crate::temporal::schedule::BlockKind;
use crate::temporal::summary::{DaySummary, Interruption};
use crate::temporal::time::{DTime, DTimeSpan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Limits {
    capacities: Vec<DTimeSpan>,
    capacity: DTimeSpan,
    minimum: DTimeSpan,
    min_chunk: DTimeSpan,
    interruptions: Vec<Interruption>,
}

impl Limits {
    pub(crate) fn capacities(&self) -> &[DTimeSpan] {
        &self.capacities
    }

    pub(crate) fn minimum(&self) -> DTimeSpan {
        self.minimum
    }

    pub(crate) fn min_chunk(&self) -> DTimeSpan {
        self.min_chunk
    }

    pub(crate) fn interruptions(&self) -> &[Interruption] {
        &self.interruptions
    }

    pub(crate) fn fits(&self, duration: DTimeSpan) -> bool {
        self.minimum <= duration && duration <= self.capacity
    }
}

pub(crate) fn limits(
    summary: &DaySummary,
    start: DTime,
    runs: Range<usize>,
    activity: &Activity,
) -> Option<Limits> {
    if runs.start >= runs.end || runs.end > summary.runs().len() {
        return None;
    }

    if summary.run_index_at(start) != Some(runs.start) {
        return None;
    }

    let (max_interruptions, breaks, eating_breaks, min_chunk) =
        policy_limits(activity.split_policy());

    let mut capacities = Vec::with_capacity(runs.len());
    let first = summary.runs()[runs.start].end() - start;

    if first < min_chunk {
        return None;
    }

    capacities.push(first);

    for index in runs.start + 1..runs.end {
        let duration = summary.runs()[index].duration();

        if duration < min_chunk {
            return None;
        }

        capacities.push(duration);
    }

    let interruptions = summary.interruptions()[runs.start..runs.end - 1].to_vec();

    if interruptions.len() as u32 > max_interruptions {
        return None;
    }

    let allowed = interruptions.iter().all(|interruption| {
        interruption
            .blocks()
            .iter()
            .all(|block| allows(block.kind(), breaks, eating_breaks))
    });

    if !allowed {
        return None;
    }

    let capacity = capacities.iter().copied().sum();
    let minimum = min_chunk * capacities.len() as u32;

    Some(Limits {
        capacities,
        capacity,
        minimum,
        min_chunk,
        interruptions,
    })
}

fn policy_limits(policy: SplitPolicy) -> (u32, bool, bool, DTimeSpan) {
    match policy {
        SplitPolicy::Contiguous => (0, false, false, DTimeSpan::zero()),
        SplitPolicy::Split {
            max_interruptions,
            breaks,
            eating_breaks,
            min_chunk,
        } => (max_interruptions, breaks, eating_breaks, min_chunk),
    }
}

fn allows(kind: BlockKind, breaks: bool, eating_breaks: bool) -> bool {
    match kind {
        BlockKind::Break => breaks,
        BlockKind::EatingBreak => eating_breaks,
        BlockKind::Academic | BlockKind::Unavailable => false,
    }
}
