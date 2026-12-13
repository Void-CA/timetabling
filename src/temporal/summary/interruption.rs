use crate::temporal::schedule::Block;
use crate::temporal::time::{DTime, DTimeSpan};

/// Episodio no académico entre dos runs consecutivos.
///
/// Sus bloques cubren todo el intervalo entre el final de un run y el inicio
/// del siguiente, incluidos los huecos sintetizados como `Unavailable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interruption {
    blocks: Vec<Block>,
}

impl Interruption {
    pub(crate) fn new(blocks: Vec<Block>) -> Self {
        debug_assert!(!blocks.is_empty());
        debug_assert!(blocks.iter().all(|block| !block.is_academic()));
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
}
