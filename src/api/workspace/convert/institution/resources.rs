use crate::api::error::ApiError;
use crate::institution::model::{Space, Teacher};

use super::availability::{availability_from_dto, availability_to_dto};
use super::error::model_error_to_api;
use crate::api::workspace::dto::{SpaceDto, TeacherDto};

pub(crate) fn space_from_dto(dto: SpaceDto) -> Result<Space, ApiError> {
    let availability = availability_from_dto(dto.availability)?;
    Space::new(dto.id, dto.name, dto.capacity, dto.tags, availability).map_err(model_error_to_api)
}

pub(crate) fn teacher_from_dto(dto: TeacherDto) -> Result<Teacher, ApiError> {
    let availability = availability_from_dto(dto.availability)?;
    Teacher::new(
        dto.id,
        dto.name,
        dto.areas,
        availability,
        dto.max_weekly_periods,
    )
    .map_err(model_error_to_api)
}

pub(crate) fn space_to_dto(space: &Space) -> SpaceDto {
    SpaceDto {
        id: space.id.clone(),
        name: space.name.clone(),
        capacity: space.capacity,
        tags: space.tags.iter().cloned().collect(),
        availability: availability_to_dto(space.availability.as_deref()),
    }
}

pub(crate) fn teacher_to_dto(teacher: &Teacher) -> TeacherDto {
    TeacherDto {
        id: teacher.id.clone(),
        name: teacher.name.clone(),
        areas: teacher.areas.iter().cloned().collect(),
        availability: availability_to_dto(teacher.availability.as_deref()),
        max_weekly_periods: teacher.max_weekly_periods,
    }
}
