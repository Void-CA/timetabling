use super::window::PauseStartWindow;
use crate::temporal::time::{DTime, DTimeSpan};

/// Política de obligatoriedad del almuerzo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum LunchPolicy {
    #[default]
    Always,
    RequiredIfAtLeast(DTimeSpan),
    Optional,
}

impl LunchPolicy {
    pub fn requires_lunch(&self, span: DTimeSpan) -> bool {
        match self {
            Self::Always => true,
            Self::RequiredIfAtLeast(minimum) => span >= *minimum,
            Self::Optional => false,
        }
    }

    pub fn default_window() -> PauseStartWindow {
        PauseStartWindow::new(
            DTime::new(11, 0, 0).expect("hora válida"),
            DTime::new(13, 0, 0).expect("hora válida"),
        )
        .expect("ventana de almuerzo válida")
    }

    pub fn target() -> DTime {
        DTime::new(12, 0, 0).expect("hora válida")
    }
}
