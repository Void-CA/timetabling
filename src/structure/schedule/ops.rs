use std::fmt;
use std::ops;

use super::model::{Block, BlockKind, Schedule, ScheduleError};

impl ops::Index<usize> for Schedule {
    type Output = Block;

    fn index(&self, index: usize) -> &Self::Output {
        &self.blocks()[index]
    }
}

impl<'a> IntoIterator for &'a Schedule {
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

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScheduleError::EmptySchedule => f.write_str("un horario no puede estar vacío"),
            ScheduleError::EmptyBlock => f.write_str("un bloque no puede tener duración cero"),
            ScheduleError::Overlapping { previous, next } => {
                write!(f, "el bloque {next} se solapa con el bloque {previous}")
            }
            ScheduleError::ExceedsDay { duration } => {
                write!(f, "el horario excede un día: {duration}")
            }
        }
    }
}

impl std::error::Error for ScheduleError {}
