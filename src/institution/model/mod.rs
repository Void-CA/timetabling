mod area;
mod availability;
mod cohort;
mod curriculum;
mod institution;
mod program;
mod section;
mod session_policy;
mod space;
mod student_group;
mod study_plan;
mod subject;
mod teacher;

pub use self::area::Area;
pub use self::availability::AvailabilityWindow;
pub use self::cohort::Cohort;
pub use self::curriculum::CurriculumEntry;
pub use self::institution::Institution;
pub use self::program::Program;
pub use self::section::Section;
pub use self::session_policy::{
    SessionLayoutRule, SessionPolicy, session_layout, valid_session_layout_override,
};
pub use self::space::Space;
pub use self::student_group::StudentGroup;
pub use self::study_plan::StudyPlan;
pub use self::subject::Subject;
pub use self::teacher::{Teacher, TeacherLoadPolicy};

use crate::institution::error::ModelError;

pub(super) fn non_empty_id(
    entity: &'static str,
    id: impl Into<String>,
) -> Result<String, ModelError> {
    let id = id.into();

    if id.trim().is_empty() {
        return Err(ModelError::EmptyId { entity });
    }

    Ok(id)
}

pub(super) fn non_empty_name(
    entity: &'static str,
    id: &str,
    name: impl Into<String>,
) -> Result<String, ModelError> {
    let name = name.into();

    if name.trim().is_empty() {
        return Err(ModelError::EmptyName {
            entity,
            id: id.to_string(),
        });
    }

    Ok(name)
}
