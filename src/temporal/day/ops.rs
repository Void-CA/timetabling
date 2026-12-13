use std::fmt;
use std::ops;

use super::block::{Block, BlockKind};
use super::interruption::Interruption;
use super::model::{DayError, DaySchedule};
use super::run::Run;

impl ops::Index<usize> for DaySchedule {
    type Output = Block;

    fn index(&self, index: usize) -> &Self::Output {
        &self.blocks()[index]
    }
}

impl<'a> IntoIterator for &'a DaySchedule {
    type Item = &'a Block;
    type IntoIter = std::slice::Iter<'a, Block>;

    fn into_iter(self) -> Self::IntoIter {
        self.blocks().iter()
    }
}

impl fmt::Display for BlockKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            BlockKind::Academic => "Academic",
            BlockKind::Break => "Break",
            BlockKind::EatingBreak => "EatingBreak",
            BlockKind::Unavailable => "Unavailable",
        };

        f.write_str(name)
    }
}

impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {} ({})", self.start(), self.end(), self.kind())
    }
}

impl fmt::Display for DayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DayError::EmptySchedule => f.write_str("un horario no puede estar vacío"),
            DayError::EmptyBlock => f.write_str("un bloque no puede tener duración cero"),
            DayError::Overlapping { previous, next } => {
                write!(f, "el bloque {next} se solapa con el bloque {previous}")
            }
            DayError::ExceedsDay { duration } => {
                write!(f, "el horario excede un día: {duration}")
            }
        }
    }
}

impl fmt::Display for Run {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} -> {} ({})",
            self.start(),
            self.end(),
            self.duration()
        )
    }
}

impl fmt::Display for Interruption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, block) in self.blocks().iter().enumerate() {
            if index > 0 {
                f.write_str(" + ")?;
            }

            write!(f, "{} {}", block.kind(), block.duration())?;
        }

        Ok(())
    }
}

impl std::error::Error for DayError {}
