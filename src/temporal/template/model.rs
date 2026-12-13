use crate::temporal::schedule::{Block, BlockKind, Schedule};
use crate::temporal::time::{DTime, DTimeSpan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateError {
    ZeroPeriod,
    ZeroGroupSize,
    ZeroPause,
    InvalidPauseKind,
    PeriodExceedsDay { period: DTimeSpan, span: DTimeSpan },
}

/// Regla de plantilla para insertar un descanso o almuerzo.
///
/// No es un [`Block`] porque no tiene una posición absoluta: se materializa al
/// construir el horario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauseRule {
    kind: BlockKind,
    duration: DTimeSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleTemplate {
    start: DTime,
    end: DTime,
    period: DTimeSpan,
    group_size: u32,
    pauses: Vec<PauseRule>,
}

impl PauseRule {
    pub fn new(kind: BlockKind, duration: DTimeSpan) -> Result<Self, TemplateError> {
        if duration.is_zero() {
            return Err(TemplateError::ZeroPause);
        }

        if !matches!(kind, BlockKind::Break | BlockKind::EatingBreak) {
            return Err(TemplateError::InvalidPauseKind);
        }

        Ok(Self { kind, duration })
    }

    pub fn kind(&self) -> BlockKind {
        self.kind
    }

    pub fn duration(&self) -> DTimeSpan {
        self.duration
    }
}

impl ScheduleTemplate {
    pub fn new(
        start: DTime,
        end: DTime,
        period: DTimeSpan,
        group_size: u32,
        pauses: Vec<PauseRule>,
    ) -> Result<Self, TemplateError> {
        if period.is_zero() {
            return Err(TemplateError::ZeroPeriod);
        }

        if group_size == 0 {
            return Err(TemplateError::ZeroGroupSize);
        }

        let span = end - start;

        if period > span {
            return Err(TemplateError::PeriodExceedsDay { period, span });
        }

        Ok(Self {
            start,
            end,
            period,
            group_size,
            pauses,
        })
    }

    pub fn start(&self) -> DTime {
        self.start
    }

    pub fn end(&self) -> DTime {
        self.end
    }

    pub fn period(&self) -> DTimeSpan {
        self.period
    }

    pub fn group_size(&self) -> u32 {
        self.group_size
    }

    pub fn pauses(&self) -> &[PauseRule] {
        &self.pauses
    }

    pub fn declared_span(&self) -> DTimeSpan {
        self.end - self.start
    }

    pub fn build(&self) -> Schedule {
        let span = self.declared_span();
        let group = self.period * self.group_size;

        let mut blocks = Vec::new();
        let mut cursor = self.start;
        let mut elapsed = DTimeSpan::zero();
        let mut pauses = self.pauses.iter();

        loop {
            if elapsed + group > span {
                break;
            }

            for _ in 0..self.group_size {
                blocks.push(academic(cursor, self.period));
                cursor = cursor + self.period;
                elapsed = elapsed + self.period;
            }

            let Some(pause) = pauses.next() else {
                break;
            };

            if elapsed + pause.duration() > span {
                break;
            }

            blocks.push(block(cursor, cursor + pause.duration(), pause.kind()));
            cursor = cursor + pause.duration();
            elapsed = elapsed + pause.duration();
        }

        if cursor != self.end {
            blocks.push(block(cursor, self.end, BlockKind::Unavailable));
        }

        Schedule::new(blocks).expect("la plantilla genera un horario válido")
    }
}

fn academic(start: DTime, duration: DTimeSpan) -> Block {
    block(start, start + duration, BlockKind::Academic)
}

fn block(start: DTime, end: DTime, kind: BlockKind) -> Block {
    Block::new(start, end, kind).expect("el bloque generado es válido")
}
