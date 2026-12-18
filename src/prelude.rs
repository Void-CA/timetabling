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
    Area, AvailabilityBoundSummary, AvailabilityWindow, Cohort, CurriculumEntry, DemandSummary,
    EvaluationReport, Institution, InstitutionBuilder, Program, Section, SectionCoverage,
    SessionAssignment, SessionLayoutRule, SessionPolicy, SlotUsage, Space, SpaceUtilization,
    StudentGroup, StudyPlan, Subject, Teacher, TeacherGroupPreference, TeacherLoad,
    TeacherLoadPolicy, TeacherLoadStatus, TeacherUtilization, ValidationReport, Validator,
    WeeklyPlan, WeeklyTableView, evaluate_plan, session_layout, valid_session_layout_override,
};
pub use crate::temporal::{
    Block, BlockKind, DTime, DTimeSpan, DayError, DaySchedule, DayTemplate, LunchPolicy, PauseRule,
    PauseStartWindow, ReservedWindow, TemplateError, TimeError, WeekCalendar, Weekday,
};
