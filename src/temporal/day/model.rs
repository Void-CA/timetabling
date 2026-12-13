use super::block::Block;
use crate::temporal::time::{DTime, DTimeSpan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayError {
    EmptySchedule,
    EmptyBlock,
    Overlapping { previous: usize, next: usize },
    ExceedsDay { duration: DTimeSpan },
}

/// La jornada concreta: una secuencia validada de bloques.
///
/// Es la única fuente de verdad temporal. Sus vistas derivadas
/// ([`DaySchedule::runs`], [`DaySchedule::interruptions`] y
/// [`DaySchedule::period_starts`]) se calculan a partir de ella.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaySchedule {
    blocks: Vec<Block>,
}

impl DaySchedule {
    pub fn new(blocks: Vec<Block>) -> Result<Self, DayError> {
        if blocks.is_empty() {
            return Err(DayError::EmptySchedule);
        }

        let mut elapsed = DTimeSpan::zero();

        for (index, pair) in blocks.windows(2).enumerate() {
            let step = pair[1].start() - pair[0].start();

            if step < pair[0].duration() {
                return Err(DayError::Overlapping {
                    previous: index,
                    next: index + 1,
                });
            }

            elapsed = elapsed + step;

            if elapsed.as_seconds() >= DTimeSpan::SECONDS_PER_DAY {
                return Err(DayError::ExceedsDay {
                    duration: elapsed + pair[1].duration(),
                });
            }
        }

        let last = blocks[blocks.len() - 1];
        let total = elapsed + last.duration();

        if total.as_seconds() > DTimeSpan::SECONDS_PER_DAY {
            return Err(DayError::ExceedsDay { duration: total });
        }

        Ok(Self { blocks })
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn starts_at(&self) -> DTime {
        self.blocks[0].start()
    }

    pub fn ends_at(&self) -> DTime {
        self.blocks[self.blocks.len() - 1].end()
    }

    pub fn total_span(&self) -> DTimeSpan {
        let first = self.blocks[0].start();
        let last = self.blocks[self.blocks.len() - 1];

        (last.start() - first) + last.duration()
    }

    pub fn academic_blocks(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(|block| block.is_academic())
    }

    pub fn academic_capacity(&self) -> DTimeSpan {
        self.academic_blocks().map(Block::duration).sum()
    }
}
