pub mod availability;
pub mod builder;
pub mod compatibility;
pub mod display;
mod error;
pub mod evaluation;
pub mod model;
pub mod plan;
pub mod validation;

#[cfg(test)]
mod tests;

pub use self::builder::InstitutionBuilder;
pub use self::display::WeeklyTableView;
pub use self::error::ModelError;
pub use self::evaluation::{
    AvailabilityBoundSummary, DemandSummary, EvaluationReport, SectionCoverage, SlotUsage,
    SpaceUtilization, TeacherGroupPreference, TeacherLoad, TeacherLoadStatus, TeacherUtilization,
    evaluate_plan,
};
pub use self::model::{
    Area, AvailabilityWindow, Cohort, CurriculumEntry, Institution, Program, Section,
    SessionLayoutRule, SessionPolicy, Space, StudentGroup, StudyPlan, Subject, Teacher,
    TeacherLoadPolicy, session_layout, valid_session_layout_override,
};
pub use self::plan::{SessionAssignment, WeeklyPlan};
pub use self::validation::{
    AssignmentRef, OverlapKind, UnplacedSession, ValidationReport, Validator, Violation,
};
