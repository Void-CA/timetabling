use crate::temporal::{BlockKind, DTimeSpan, TemplateError};

/// Regla de plantilla para insertar un descanso o almuerzo.
///
/// No es un [`Block`] porque no tiene una posición absoluta: se materializa al
/// construir el horario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauseRule {
    kind: BlockKind,
    duration: DTimeSpan,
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

pub fn pause(kind: BlockKind, minutes: u32) -> PauseRule {
    PauseRule::new(kind, DTimeSpan::from_minutes(minutes)).expect("pausa válida")
}

pub fn break_pause(minutes: u32) -> PauseRule {
    pause(BlockKind::Break, minutes)
}

pub fn eating_break_pause(minutes: u32) -> PauseRule {
    pause(BlockKind::EatingBreak, minutes)
}
