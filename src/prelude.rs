//! Tipos del dominio de uso frecuente.
//!
//! Pensado para importarse en bloque:
//!
//! ```text
//! use crate::prelude::*;
//! ```

pub use crate::activity::{Activity, ActivityError, ActivityType, SplitPolicy};
pub use crate::placement::Placement;
pub use crate::temporal::{
    Block, BlockKind, DTime, DTimeSpan, DaySummary, Interruption, PauseRule, Run, Schedule,
    ScheduleError, ScheduleTemplate, TemplateError, TimeError,
};
