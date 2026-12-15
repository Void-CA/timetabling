mod area;
mod availability;
mod cohort;
mod institution;
mod section;
mod session_policy;
mod space;
mod student_group;
mod subject;
mod teacher;

pub use self::area::Area;
pub use self::availability::AvailabilityWindow;
pub use self::cohort::Cohort;
pub use self::institution::Institution;
pub use self::section::Section;
pub use self::session_policy::{session_layout, valid_session_layout_override};
pub use self::space::Space;
pub use self::student_group::StudentGroup;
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
