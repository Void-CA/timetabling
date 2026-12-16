use super::lunch::LunchPolicy;
use super::window::PauseStartWindow;
use crate::temporal::time::DTimeSpan;
use crate::temporal::{BlockKind, TemplateError};

/// Regla de plantilla para insertar un descanso o almuerzo.
///
/// No es un [`Block`] porque no tiene una posición absoluta: se materializa al
/// construir el horario.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PauseRule {
    kind: BlockKind,
    duration: DTimeSpan,
    window: Option<PauseStartWindow>,
}

impl PauseRule {
    pub fn new(kind: BlockKind, duration: DTimeSpan) -> Result<Self, TemplateError> {
        let window = if kind == BlockKind::EatingBreak {
            Some(LunchPolicy::default_window())
        } else {
            None
        };

        Self::with_start_window(kind, duration, window)
    }

    pub fn with_start_window(
        kind: BlockKind,
        duration: DTimeSpan,
        window: Option<PauseStartWindow>,
    ) -> Result<Self, TemplateError> {
        if duration.is_zero() {
            return Err(TemplateError::ZeroPause);
        }

        if !matches!(kind, BlockKind::Break | BlockKind::EatingBreak) {
            return Err(TemplateError::InvalidPauseKind);
        }

        Ok(Self {
            kind,
            duration,
            window,
        })
    }

    pub fn kind(&self) -> BlockKind {
        self.kind
    }

    pub fn duration(&self) -> DTimeSpan {
        self.duration
    }

    pub fn window(&self) -> Option<PauseStartWindow> {
        self.window
    }
}

pub fn break_pause(minutes: u32) -> PauseRule {
    PauseRule::new(BlockKind::Break, DTimeSpan::from_minutes(minutes)).expect("pausa válida")
}

pub fn eating_break_pause(minutes: u32) -> PauseRule {
    PauseRule::new(BlockKind::EatingBreak, DTimeSpan::from_minutes(minutes)).expect("pausa válida")
}
