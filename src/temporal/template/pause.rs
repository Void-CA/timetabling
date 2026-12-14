use crate::temporal::time::DTime;
use crate::temporal::{BlockKind, DTimeSpan, TemplateError};

/// Ventana inclusiva para el inicio de una pausa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartWindow {
    earliest: DTime,
    latest: DTime,
}

impl StartWindow {
    pub fn new(earliest: DTime, latest: DTime) -> Result<Self, TemplateError> {
        if earliest > latest {
            return Err(TemplateError::InvalidPauseWindow { earliest, latest });
        }

        Ok(Self { earliest, latest })
    }

    pub fn lunch() -> Self {
        Self {
            earliest: DTime::new(11, 0, 0).expect("hora válida"),
            latest: DTime::new(13, 0, 0).expect("hora válida"),
        }
    }

    pub fn earliest(&self) -> DTime {
        self.earliest
    }

    pub fn latest(&self) -> DTime {
        self.latest
    }

    pub fn contains(&self, time: DTime) -> bool {
        self.earliest <= time && time <= self.latest
    }
}

/// Regla de plantilla para insertar un descanso o almuerzo.
///
/// No es un [`Block`] porque no tiene una posición absoluta: se materializa al
/// construir el horario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauseRule {
    kind: BlockKind,
    duration: DTimeSpan,
    window: Option<StartWindow>,
}

impl PauseRule {
    pub fn new(kind: BlockKind, duration: DTimeSpan) -> Result<Self, TemplateError> {
        let window = if kind == BlockKind::EatingBreak {
            Some(StartWindow::lunch())
        } else {
            None
        };

        Self::with_window(kind, duration, window)
    }

    pub fn with_window(
        kind: BlockKind,
        duration: DTimeSpan,
        window: Option<StartWindow>,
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

    pub fn window(&self) -> Option<StartWindow> {
        self.window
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
