mod area;
mod curriculum;
mod program;
mod study_plan;
mod subject;

pub(crate) use self::area::{area_from_dto, area_to_dto};
pub(crate) use self::curriculum::{curriculum_from_dto, curriculum_to_dto};
pub(crate) use self::program::{program_from_dto, program_to_dto};
pub(crate) use self::study_plan::{study_plan_from_dto, study_plan_to_dto};
pub(crate) use self::subject::{subject_from_dto, subject_to_dto};
