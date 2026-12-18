use super::interruption::Interruption;
use crate::temporal::day::{Block, BlockKind, DaySchedule};
use crate::temporal::time::{DTime, DTimeSpan};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlacementWindow {
    start: DTime,
    end: DTime,
}

impl PlacementWindow {
    fn new(start: DTime, end: DTime) -> Self {
        Self { start, end }
    }

    pub(crate) fn end(&self) -> DTime {
        self.end
    }

    pub(crate) fn duration(&self) -> DTimeSpan {
        self.end - self.start
    }

    pub(crate) fn contains(&self, time: DTime) -> bool {
        (time - self.start) < self.duration()
    }
}

/// Ventanas académicas continuas y episodios no académicos entre ellas.
///
/// Es un cálculo privado de assignment: no forma parte de `DaySchedule`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DayPlacementLayout {
    windows: Vec<PlacementWindow>,
    interruptions: Vec<Interruption>,
}

impl DayPlacementLayout {
    pub(crate) fn from_day(day: &DaySchedule) -> Self {
        let blocks = day.blocks();
        let ranges = academic_ranges(blocks);
        let windows = ranges
            .iter()
            .map(|(first, last)| PlacementWindow::new(blocks[*first].start(), blocks[*last].end()))
            .collect();
        let interruptions = ranges
            .windows(2)
            .map(|pair| build_interruption(blocks, pair[0].1, pair[1].0))
            .collect();

        Self {
            windows,
            interruptions,
        }
    }

    pub(crate) fn windows(&self) -> &[PlacementWindow] {
        &self.windows
    }

    pub(crate) fn interruptions(&self) -> &[Interruption] {
        &self.interruptions
    }
}

fn academic_ranges(blocks: &[Block]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut index = 0;

    while index < blocks.len() {
        if !blocks[index].is_academic() {
            index += 1;
            continue;
        }

        let first = index;
        let mut last = index;

        while last + 1 < blocks.len()
            && blocks[last + 1].is_academic()
            && blocks[last + 1].start() == blocks[last].end()
        {
            last += 1;
        }

        ranges.push((first, last));
        index = last + 1;
    }

    ranges
}

fn build_interruption(blocks: &[Block], last_of_window: usize, next_window: usize) -> Interruption {
    let mut gap_blocks = Vec::new();
    let mut cursor = blocks[last_of_window].end();

    for block in &blocks[last_of_window + 1..next_window] {
        if block.start() > cursor {
            gap_blocks.push(gap(cursor, block.start()));
        }

        gap_blocks.push(*block);
        cursor = block.end();
    }

    if cursor < blocks[next_window].start() {
        gap_blocks.push(gap(cursor, blocks[next_window].start()));
    }

    Interruption::new(gap_blocks)
}

fn gap(start: DTime, end: DTime) -> Block {
    Block::new(start, end, BlockKind::Unavailable).expect("el hueco tiene duración positiva")
}
