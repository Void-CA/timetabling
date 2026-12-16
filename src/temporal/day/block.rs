use crate::temporal::{DTime, DTimeSpan, DayError};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum BlockKind {
    Academic,
    Break,
    EatingBreak,
    Unavailable,
}

/// Unidad atómica del horario: un intervalo con un tipo.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Block {
    start: DTime,
    end: DTime,
    kind: BlockKind,
}

impl Block {
    pub fn new(start: DTime, end: DTime, kind: BlockKind) -> Result<Self, DayError> {
        let block = Self { start, end, kind };

        if block.duration().is_zero() {
            return Err(DayError::EmptyBlock);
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
