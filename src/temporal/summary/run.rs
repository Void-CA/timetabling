use crate::temporal::schedule::Block;
use crate::temporal::time::{DTime, DTimeSpan};

/// Grupo máximo de bloques académicos contiguos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    blocks: Vec<Block>,
}

impl Run {
    pub(crate) fn new(blocks: Vec<Block>) -> Self {
        debug_assert!(!blocks.is_empty());
        debug_assert!(blocks.iter().all(Block::is_academic));
        debug_assert!(
            blocks
                .windows(2)
                .all(|pair| pair[0].end() == pair[1].start())
        );

        Self { blocks }
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn start(&self) -> DTime {
        self.blocks[0].start()
    }

    pub fn end(&self) -> DTime {
        self.blocks[self.blocks.len() - 1].end()
    }

    pub fn duration(&self) -> DTimeSpan {
        self.end() - self.start()
    }

    pub fn period_starts(&self) -> impl Iterator<Item = DTime> + '_ {
        self.blocks.iter().map(Block::start)
    }

    pub(crate) fn contains(&self, time: DTime) -> bool {
        (time - self.start()) < self.duration()
    }
}
