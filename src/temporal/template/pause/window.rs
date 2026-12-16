use crate::temporal::{DTime, TemplateError};

/// Ventana inclusiva para el inicio de una pausa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PauseStartWindow {
    earliest: DTime,
    latest: DTime,
}

impl PauseStartWindow {
    pub fn new(earliest: DTime, latest: DTime) -> Result<Self, TemplateError> {
        if earliest > latest {
            return Err(TemplateError::InvalidPauseWindow { earliest, latest });
        }

        Ok(Self { earliest, latest })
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
