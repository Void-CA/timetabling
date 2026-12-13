use std::ops::Range;

use super::activity::{Activity, SplitPolicy};
use crate::temporal::day::{BlockKind, Interruption, Run};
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
    runs: &[Run],
    interruptions: &[Interruption],
    start: DTime,
    run_range: Range<usize>,
    activity: &Activity,
) -> Option<Limits> {
    if run_range.start >= run_range.end || run_range.end > runs.len() {
        return None;
    }

    if !runs[run_range.start].contains(start) {
        return None;
    }

    let (max_interruptions, breaks, eating_breaks, min_chunk) =
        policy_limits(activity.split_policy());

    let mut capacities = Vec::with_capacity(run_range.len());
    let first = runs[run_range.start].end() - start;

    if first < min_chunk {
        return None;
    }

    capacities.push(first);

    for run in &runs[run_range.start + 1..run_range.end] {
        let duration = run.duration();

        if duration < min_chunk {
            return None;
        }

        capacities.push(duration);
    }

    let crossed = interruptions[run_range.start..run_range.end - 1].to_vec();

    if crossed.len() as u32 > max_interruptions {
        return None;
    }

    let allowed = crossed.iter().all(|interruption| {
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
        interruptions: crossed,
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
