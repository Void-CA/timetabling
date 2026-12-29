use crate::api::error::ApiError;
use crate::institution::model::Institution;

use super::academic::{
    area_from_dto, curriculum_from_dto, program_from_dto, study_plan_from_dto, subject_from_dto,
};
use super::calendar::calendar_from_dto;
use super::cohorts::{cohort_from_dto, student_group_from_dto};
use super::load_policy::load_policy_from_dto;
use super::resources::{space_from_dto, teacher_from_dto};
use super::sections::section_from_dto;
use super::session_policy::session_policy_from_dto;
use crate::api::workspace::dto::InstitutionDto;

pub(crate) fn institution_from_dto(dto: InstitutionDto) -> Result<Institution, ApiError> {
    let calendar = calendar_from_dto(dto.calendar)?;
    let session_policy = session_policy_from_dto(dto.session_policy);
    let policy = load_policy_from_dto(dto.load_policy);
    let mut builder = Institution::builder(calendar)
        .session_policy(session_policy)
        .load_policy(policy);

    for area in dto.areas {
        builder = builder.area(area_from_dto(area)?);
    }

    for subject in dto.subjects {
        builder = builder.subject(subject_from_dto(subject)?);
    }

    for program in dto.programs {
        builder = builder.program(program_from_dto(program)?);
    }

    for study_plan in dto.study_plans {
        builder = builder.study_plan(study_plan_from_dto(study_plan)?);
    }

    for entry in dto.curriculum {
        builder = builder.curriculum_entry(curriculum_from_dto(entry));
    }

    for cohort in dto.cohorts {
        builder = builder.cohort(cohort_from_dto(cohort)?);
    }

    for group in dto.student_groups {
        builder = builder.student_group(student_group_from_dto(group)?);
    }

    for space in dto.spaces {
        builder = builder.space(space_from_dto(space)?);
    }

    for teacher in dto.teachers {
        builder = builder.teacher(teacher_from_dto(teacher)?);
    }

    for section in dto.sections {
        builder = builder.section(section_from_dto(section)?);
    }

    builder.build().map_err(|errors| {
        ApiError::validation(
            "invalid_institution",
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
            "institution",
        )
    })
}
