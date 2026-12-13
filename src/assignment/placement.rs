use std::fmt;

use crate::temporal::schedule::Block;
use crate::temporal::summary::Interruption;
use crate::temporal::time::{DTime, DTimeSpan};

/// Asignación concreta de una actividad a un horario.
///
/// Sus partes son bloques académicos absolutos y las interrupciones son los
/// episodios que atraviesa entre una parte y la siguiente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    parts: Vec<Block>,
    interruptions: Vec<Interruption>,
}

impl Placement {
    pub(crate) fn new(parts: Vec<Block>, interruptions: Vec<Interruption>) -> Self {
        debug_assert!(!parts.is_empty());
        debug_assert!(parts.iter().all(Block::is_academic));
        debug_assert_eq!(parts.len() - 1, interruptions.len());

        Self {
            parts,
            interruptions,
        }
    }

    pub fn start(&self) -> DTime {
        self.parts[0].start()
    }

    pub fn end(&self) -> DTime {
        self.parts[self.parts.len() - 1].end()
    }

    pub fn parts(&self) -> &[Block] {
        &self.parts
    }

    pub fn pieces(&self) -> impl Iterator<Item = DTimeSpan> + '_ {
        self.parts.iter().map(Block::duration)
    }

    pub fn interruptions(&self) -> &[Interruption] {
        &self.interruptions
    }
}

impl fmt::Display for Placement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {} (", self.start(), self.end())?;

        for (index, piece) in self.pieces().enumerate() {
            if index > 0 {
                f.write_str(" + ")?;
            }

            write!(f, "{piece}")?;
        }

        if !self.interruptions().is_empty() {
            f.write_str(" | ")?;

            for (index, interruption) in self.interruptions().iter().enumerate() {
                if index > 0 {
                    f.write_str("; ")?;
                }

                write!(f, "{interruption}")?;
            }
        }

        f.write_str(")")
    }
}
