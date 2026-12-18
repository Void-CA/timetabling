use crate::temporal::time::DTimeSpan;

/// Cómo puede fragmentarse una actividad para ocupar varios tramos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitPolicy {
    Contiguous,
    Split {
        max_interruptions: u32,
        breaks: bool,
        eating_breaks: bool,
        minimum_chunk: DTimeSpan,
    },
}

impl SplitPolicy {
    pub fn permissive() -> Self {
        Self::Split {
            max_interruptions: u32::MAX,
            breaks: true,
            eating_breaks: true,
            minimum_chunk: DTimeSpan::zero(),
        }
    }
}
