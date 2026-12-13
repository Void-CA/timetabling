use crate::temporal::time::{DTime, DTimeSpan};

use super::block::{Block, BlockKind};
use super::interruption::Interruption;
use super::model::DaySchedule;
use super::run::Run;

impl DaySchedule {
    /// Agrupa los bloques académicos contiguos en runs.
    pub fn runs(&self) -> Vec<Run> {
        let blocks = self.blocks();

        run_ranges(blocks)
            .into_iter()
            .map(|(first, last)| Run::new(blocks[first..=last].to_vec()))
            .collect()
    }

    /// Construye los episodios no académicos entre runs consecutivos.
    pub fn interruptions(&self) -> Vec<Interruption> {
        let blocks = self.blocks();
        let ranges = run_ranges(blocks);

        ranges
            .windows(2)
            .map(|pair| build_interruption(blocks, pair[0].1, pair[1].0))
            .collect()
    }

    /// Inicios de cada período académico, incluidos los que quedan dentro de un run.
    pub fn period_starts(&self) -> impl Iterator<Item = DTime> + '_ {
        self.blocks()
            .iter()
            .filter(|block| block.is_academic())
            .map(Block::start)
    }

    /// Índice del run que contiene un instante.
    pub fn run_index_at(&self, time: DTime) -> Option<usize> {
        self.runs().iter().position(|run| run.contains(time))
    }

    /// Run de mayor duración.
    pub fn longest_run(&self) -> Option<Run> {
        self.runs().into_iter().max_by_key(|run| run.duration())
    }

    /// Duraciones de todos los runs.
    pub fn run_lengths(&self) -> impl Iterator<Item = DTimeSpan> {
        self.runs().into_iter().map(|run| run.duration())
    }

    /// Duración media de los runs, si existe alguno.
    pub fn mean_run(&self) -> Option<DTimeSpan> {
        let runs = self.runs();

        if runs.is_empty() {
            return None;
        }

        let total: DTimeSpan = runs.iter().map(Run::duration).sum();

        Some(total / runs.len() as u32)
    }
}

fn run_ranges(blocks: &[Block]) -> Vec<(usize, usize)> {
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
