use super::super::activity::Activity;
use super::super::feasibility::limits;
use super::super::interruption::Interruption;
use super::super::placement::Placement;
use super::super::plan::Plan;
use crate::temporal::day::{Block, BlockKind, DaySchedule};
use crate::temporal::time::{DTime, DTimeSpan};

impl Placement {
    pub fn find(day: &DaySchedule, activity: &Activity) -> Vec<Placement> {
        let plan = Plan::from_day(day);

        Self::iter(day, &plan, activity).collect()
    }

    pub fn can_host(day: &DaySchedule, activity: &Activity) -> bool {
        let plan = Plan::from_day(day);

        Self::iter(day, &plan, activity).next().is_some()
    }

    fn iter<'a>(
        day: &'a DaySchedule,
        plan: &'a Plan,
        activity: &'a Activity,
    ) -> impl Iterator<Item = Placement> + 'a {
        day.blocks()
            .iter()
            .filter(|block| block.is_academic())
            .map(Block::start)
            .filter_map(move |start| Self::at(plan, start, activity))
    }

    fn at(plan: &Plan, start: DTime, activity: &Activity) -> Option<Placement> {
        let window_index = plan
            .windows()
            .iter()
            .position(|window| window.contains(start))?;
        let duration = activity.duration();

        for end in window_index + 1..=plan.windows().len() {
            let limits = limits(plan, start, window_index..end, activity)?;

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
