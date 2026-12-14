//! Tipos del dominio de uso frecuente.
//!
//! Pensado para importarse en bloque:
//!
//! ```text
//! use crate::prelude::*;
//! ```

pub use crate::assignment::{
    Activity, ActivityError, ActivityType, Interruption, Placement, SplitPolicy,
};
pub use crate::temporal::{
    Block, BlockKind, DTime, DTimeSpan, DayError, DaySchedule, DayTemplate, LunchPolicy, PauseRule,
    PauseStartWindow, TemplateError, TimeError,
};
