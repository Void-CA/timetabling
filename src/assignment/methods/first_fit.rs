use crate::temporal::day::{Block, BlockKind, DaySchedule, Interruption, Run};
use crate::temporal::time::{DTime, DTimeSpan};

use super::super::activity::Activity;
use super::super::feasibility::limits;
use super::super::placement::Placement;

impl Placement {
    pub fn find(day: &DaySchedule, activity: &Activity) -> Vec<Placement> {
        let runs = day.runs();
        let interruptions = day.interruptions();

        Self::iter(&runs, &interruptions, activity).collect()
    }

    pub fn can_host(day: &DaySchedule, activity: &Activity) -> bool {
        let runs = day.runs();
        let interruptions = day.interruptions();

        Self::iter(&runs, &interruptions, activity).next().is_some()
    }

    fn iter<'a>(
        runs: &'a [Run],
        interruptions: &'a [Interruption],
        activity: &'a Activity,
    ) -> impl Iterator<Item = Placement> + 'a {
        runs.iter()
            .flat_map(|run| run.period_starts())
            .filter_map(move |start| Self::at(runs, interruptions, start, activity))
    }

    fn at(
        runs: &[Run],
        interruptions: &[Interruption],
        start: DTime,
        activity: &Activity,
    ) -> Option<Placement> {
        let run_index = runs.iter().position(|run| run.contains(start))?;
        let duration = activity.duration();

        for end in run_index + 1..=runs.len() {
            let limits = limits(runs, interruptions, start, run_index..end, activity)?;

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
