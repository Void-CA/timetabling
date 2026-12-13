//! Tipos del dominio de uso frecuente.
//!
//! Pensado para importarse en bloque:
//!
//! ```text
//! use crate::prelude::*;
//! ```

pub use crate::activity::{Activity, ActivityError, ActivityType, SplitPolicy};
pub use crate::placement::Placement;
pub use crate::structure::{
    Block, BlockKind, DaySummary, Interruption, PauseRule, Run, Schedule, ScheduleError,
    ScheduleTemplate, TemplateError,
};
pub use crate::time::{DTime, DTimeSpan, TimeError};
