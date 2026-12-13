use crate::temporal::time::{DTime, DTimeSpan};

/// Tipo de un bloque del horario.
///
/// `Unavailable` agrupa tanto el tiempo no asignado explícitamente como los
/// huecos que no están cubiertos por ningún bloque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BlockKind {
    Academic,
    Break,
    EatingBreak,
    Unavailable,
}

/// Unidad atómica del horario: un intervalo con un tipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Block {
    start: DTime,
    end: DTime,
    kind: BlockKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    EmptySchedule,
    EmptyBlock,
    Overlapping { previous: usize, next: usize },
    ExceedsDay { duration: DTimeSpan },
}

/// La jornada concreta: una secuencia validada de bloques.
///
/// Es la única fuente de verdad temporal. Las vistas derivadas, como
/// [`DaySummary`](crate::temporal::summary::DaySummary), se calculan a partir
/// de ella.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    blocks: Vec<Block>,
}

impl Block {
    pub fn new(start: DTime, end: DTime, kind: BlockKind) -> Result<Self, ScheduleError> {
        let block = Self { start, end, kind };

        if block.duration().is_zero() {
            return Err(ScheduleError::EmptyBlock);
        }

        Ok(block)
    }

    pub fn start(&self) -> DTime {
        self.start
    }

    pub fn end(&self) -> DTime {
        self.end
    }

    pub fn duration(&self) -> DTimeSpan {
        self.end - self.start
    }

    pub fn kind(&self) -> BlockKind {
        self.kind
    }

    pub fn is_academic(&self) -> bool {
        self.kind == BlockKind::Academic
    }
}

impl Schedule {
    pub fn new(blocks: Vec<Block>) -> Result<Self, ScheduleError> {
        if blocks.is_empty() {
            return Err(ScheduleError::EmptySchedule);
        }

        let mut elapsed = DTimeSpan::zero();

        for (index, pair) in blocks.windows(2).enumerate() {
            let step = pair[1].start() - pair[0].start();

            if step < pair[0].duration() {
                return Err(ScheduleError::Overlapping {
                    previous: index,
                    next: index + 1,
                });
            }

            elapsed = elapsed + step;

            if elapsed.as_seconds() >= DTimeSpan::SECONDS_PER_DAY {
                return Err(ScheduleError::ExceedsDay {
                    duration: elapsed + pair[1].duration(),
                });
            }
        }

        let last = blocks[blocks.len() - 1];
        let total = elapsed + last.duration();

        if total.as_seconds() > DTimeSpan::SECONDS_PER_DAY {
            return Err(ScheduleError::ExceedsDay { duration: total });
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
