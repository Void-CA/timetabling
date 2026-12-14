use crate::temporal::{BlockKind, DTime, DTimeSpan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateError {
    ZeroPeriod,
    ZeroGroupSize,
    ZeroPause,
    InvalidPauseKind,
    InvalidPauseWindow {
        earliest: DTime,
        latest: DTime,
    },
    PeriodExceedsDay {
        period: DTimeSpan,
        span: DTimeSpan,
    },
    PauseDoesNotFit {
        kind: BlockKind,
        duration: DTimeSpan,
        remaining: DTimeSpan,
    },
    PauseWindowMissed {
        kind: BlockKind,
        earliest: DTime,
        latest: DTime,
    },
    MissingLunch,
    MultipleLunchPauses,
}
