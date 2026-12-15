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
pub use crate::institution::{
    Area, AvailabilityWindow, Cohort, Institution, InstitutionBuilder, Section, SessionAssignment,
    Space, StudentGroup, Subject, Teacher, TeacherLoadPolicy, ValidationReport, Validator,
    WeeklyPlan, session_layout, valid_session_layout_override,
};
pub use crate::temporal::{
    Block, BlockKind, DTime, DTimeSpan, DayError, DaySchedule, DayTemplate, LunchPolicy, PauseRule,
    PauseStartWindow, ReservedWindow, TemplateError, TimeError, WeekCalendar, Weekday,
};
