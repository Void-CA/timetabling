use crate::api::error::ApiError;
use crate::institution::model::Institution;

use super::academic::{
    area_from_dto, curriculum_entry_from_dto, program_from_dto, subject_from_dto,
};
use super::calendar::calendar_from_dto;
use super::demands::{demand_from_dto, group_from_dto};
use super::resources::{space_from_dto, teacher_from_dto};
use crate::api::workspace::dto::InstitutionDto;

pub(crate) fn institution_from_dto(dto: InstitutionDto) -> Result<Institution, ApiError> {
    let calendar = calendar_from_dto(dto.calendar)?;
    let mut builder = Institution::builder(calendar)
        .offer_term(dto.offer_term)
        .max_group_size(dto.max_group_size);

    for area in dto.areas {
        builder = builder.area(area_from_dto(area)?);
    }

    for subject in dto.subjects {
        builder = builder.subject(subject_from_dto(subject)?);
    }

    for program in dto.programs {
        builder = builder.program(program_from_dto(program)?);
    }

    for entry in dto.curriculum {
        builder = builder.curriculum_entry(curriculum_entry_from_dto(entry));
    }

    for space in dto.spaces {
        builder = builder.space(space_from_dto(space)?);
    }

    for teacher in dto.teachers {
        builder = builder.teacher(teacher_from_dto(teacher)?);
    }

    for demand in dto.demands {
        builder = builder.demand(demand_from_dto(demand));
    }

    for group in dto.groups {
        builder = builder.group(group_from_dto(group)?);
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
