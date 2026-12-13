use crate::temporal::day::{Block, BlockKind, DaySchedule};
use crate::temporal::time::{DTime, DTimeSpan};

use super::interruption::Interruption;
use super::run::Run;

/// Vista descriptiva derivada de un [`DaySchedule`].
///
/// No es fuente de verdad: solo agrupa los bloques académicos en runs y los
/// bloques no académicos entre runs en interrupciones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaySummary {
    runs: Vec<Run>,
    interruptions: Vec<Interruption>,
}

impl DaySummary {
    pub fn from_schedule(schedule: &DaySchedule) -> Self {
        let blocks = schedule.blocks();
        let mut runs = Vec::new();
        let mut interruptions = Vec::new();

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

            runs.push(Run::new(blocks[first..=last].to_vec()));

            let next_academic = (last + 1..blocks.len()).find(|&i| blocks[i].is_academic());

            if let Some(next_academic) = next_academic {
                interruptions.push(build_interruption(blocks, last, next_academic));
            }

            index = last + 1;
        }

        Self {
            runs,
            interruptions,
        }
    }

    pub fn runs(&self) -> &[Run] {
        &self.runs
    }

    pub fn interruptions(&self) -> &[Interruption] {
        &self.interruptions
    }

    pub fn period_starts(&self) -> impl Iterator<Item = DTime> + '_ {
        self.runs.iter().flat_map(|run| run.period_starts())
    }

    pub fn run_index_at(&self, time: DTime) -> Option<usize> {
        self.runs.iter().position(|run| run.contains(time))
    }

    pub fn longest_run(&self) -> Option<&Run> {
        self.runs.iter().max_by_key(|run| run.duration())
    }

    pub fn run_lengths(&self) -> impl Iterator<Item = DTimeSpan> + '_ {
        self.runs.iter().map(Run::duration)
    }

    pub fn mean_run(&self) -> Option<DTimeSpan> {
        if self.runs.is_empty() {
            return None;
        }

        let total: DTimeSpan = self.run_lengths().sum();

        Some(total / self.runs.len() as u32)
    }
}

impl DaySchedule {
    pub fn summary(&self) -> DaySummary {
        DaySummary::from_schedule(self)
    }
}

fn build_interruption(blocks: &[Block], last_of_run: usize, next_run: usize) -> Interruption {
    let mut gap_blocks = Vec::new();
    let mut cursor = blocks[last_of_run].end();

    for block in &blocks[last_of_run + 1..next_run] {
        if block.start() > cursor {
            gap_blocks.push(gap(cursor, block.start()));
        }

        gap_blocks.push(*block);
        cursor = block.end();
    }

    if cursor < blocks[next_run].start() {
        gap_blocks.push(gap(cursor, blocks[next_run].start()));
    }

    Interruption::new(gap_blocks)
}

fn gap(start: DTime, end: DTime) -> Block {
    Block::new(start, end, BlockKind::Unavailable).expect("el hueco tiene duración positiva")
}
