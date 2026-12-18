use super::super::activity::Activity;
use super::super::day_layout::DayPlacementLayout;
use super::super::feasibility::placement_limits;
use super::super::interruption::Interruption;
use super::super::placement::Placement;
use crate::temporal::day::{Block, BlockKind, DaySchedule};
use crate::temporal::time::{DTime, DTimeSpan};

impl Placement {
    pub fn find(day: &DaySchedule, activity: &Activity) -> Vec<Placement> {
        let layout = DayPlacementLayout::from_day(day);

        Self::iter(day, &layout, activity).collect()
    }

    pub fn can_host(day: &DaySchedule, activity: &Activity) -> bool {
        let layout = DayPlacementLayout::from_day(day);

        Self::iter(day, &layout, activity).next().is_some()
    }

    fn iter<'a>(
        day: &'a DaySchedule,
        layout: &'a DayPlacementLayout,
        activity: &'a Activity,
    ) -> impl Iterator<Item = Placement> + 'a {
        day.blocks()
            .iter()
            .filter(|block| block.is_academic())
            .map(Block::start)
            .filter_map(move |start| Self::placement_at(layout, start, activity))
    }

    fn placement_at(
        layout: &DayPlacementLayout,
        start: DTime,
        activity: &Activity,
    ) -> Option<Placement> {
        let window_index = layout
            .windows()
            .iter()
            .position(|window| window.contains(start))?;
        let duration = activity.duration();

        for end in window_index + 1..=layout.windows().len() {
            let limits = placement_limits(layout, start, window_index..end, activity)?;

            if limits.fits(duration) {
                let pieces =
                    distribute_pieces(limits.window_capacities(), duration, limits.minimum_chunk());

                return Some(Placement::new(
                    build_parts(start, &pieces, limits.interruptions()),
                    limits.interruptions().to_vec(),
                ));
            }

            if duration < limits.minimum_duration() {
                return None;
            }
        }

        None
    }
}

fn build_parts(start: DTime, pieces: &[DTimeSpan], interruptions: &[Interruption]) -> Vec<Block> {
    let mut parts = Vec::with_capacity(pieces.len());
    let mut cursor = start;

    for (index, piece) in pieces.iter().enumerate() {
        let end = cursor + *piece;

        parts.push(Block::new(cursor, end, BlockKind::Academic).expect("el trozo es válido"));

        cursor = interruptions.get(index).map_or(end, Interruption::end);
    }

    parts
}

fn distribute_pieces(
    window_capacities: &[DTimeSpan],
    total: DTimeSpan,
    minimum_chunk: DTimeSpan,
) -> Vec<DTimeSpan> {
    let mut remaining = total;
    let mut pieces = Vec::with_capacity(window_capacities.len());

    for (index, capacity) in window_capacities.iter().enumerate() {
        let rest = (window_capacities.len() - index - 1) as u32;
        let floor = minimum_chunk * rest;
        let room = remaining - floor;
        let piece = if *capacity < room { *capacity } else { room };

        pieces.push(piece);
        remaining = remaining - piece;
    }

    debug_assert!(remaining.is_zero());

    pieces
}
