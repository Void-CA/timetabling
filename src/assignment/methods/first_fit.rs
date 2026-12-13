use crate::temporal::schedule::{Block, BlockKind};
use crate::temporal::summary::{DaySummary, Interruption};
use crate::temporal::time::{DTime, DTimeSpan};

use super::super::activity::Activity;
use super::super::feasibility::limits;
use super::super::placement::Placement;

impl Placement {
    pub fn find(summary: &DaySummary, activity: &Activity) -> Vec<Placement> {
        Self::iter(summary, activity).collect()
    }

    pub fn can_host(summary: &DaySummary, activity: &Activity) -> bool {
        Self::iter(summary, activity).next().is_some()
    }

    fn iter<'a>(
        summary: &'a DaySummary,
        activity: &'a Activity,
    ) -> impl Iterator<Item = Placement> + 'a {
        summary
            .period_starts()
            .filter_map(move |start| Self::at(summary, start, activity))
    }

    fn at(summary: &DaySummary, start: DTime, activity: &Activity) -> Option<Placement> {
        let run_index = summary.run_index_at(start)?;
        let duration = activity.duration();

        for end in run_index + 1..=summary.runs().len() {
            let limits = limits(summary, start, run_index..end, activity)?;

            if limits.fits(duration) {
                let pieces = distribute(limits.capacities(), duration, limits.min_chunk());

                return Some(Placement::new(
                    parts(start, &pieces, limits.interruptions()),
                    limits.interruptions().to_vec(),
                ));
            }

            if duration < limits.minimum() {
                return None;
            }
        }

        None
    }
}

fn parts(start: DTime, pieces: &[DTimeSpan], interruptions: &[Interruption]) -> Vec<Block> {
    let mut parts = Vec::with_capacity(pieces.len());
    let mut cursor = start;

    for (index, piece) in pieces.iter().enumerate() {
        let end = cursor + *piece;

        parts.push(Block::new(cursor, end, BlockKind::Academic).expect("el trozo es válido"));

        cursor = interruptions.get(index).map_or(end, Interruption::end);
    }

    parts
}

fn distribute(capacities: &[DTimeSpan], total: DTimeSpan, min_chunk: DTimeSpan) -> Vec<DTimeSpan> {
    let mut remaining = total;
    let mut pieces = Vec::with_capacity(capacities.len());

    for (index, capacity) in capacities.iter().enumerate() {
        let rest = (capacities.len() - index - 1) as u32;
        let floor = min_chunk * rest;
        let room = remaining - floor;
        let piece = if *capacity < room { *capacity } else { room };

        pieces.push(piece);
        remaining = remaining - piece;
    }

    debug_assert!(remaining.is_zero());

    pieces
}
