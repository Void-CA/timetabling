use crate::api::error::ApiError;
use crate::institution::model::{Cohort, StudentGroup};

use super::error::model_error_to_api;
use crate::api::workspace::dto::{CohortDto, StudentGroupDto};

pub(crate) fn cohort_from_dto(dto: CohortDto) -> Result<Cohort, ApiError> {
    let mut built = Cohort::new(dto.id, dto.name).map_err(model_error_to_api)?;
    built.study_plan_id = dto.study_plan_id;
    built.level = dto.level;
    built.students = dto.students;
    Ok(built)
}

pub(crate) fn student_group_from_dto(dto: StudentGroupDto) -> Result<StudentGroup, ApiError> {
    StudentGroup::new(dto.id, dto.cohort_id, dto.size).map_err(model_error_to_api)
}

pub(crate) fn cohort_to_dto(cohort: &Cohort) -> CohortDto {
    CohortDto {
        id: cohort.id.clone(),
        name: cohort.name.clone(),
        study_plan_id: cohort.study_plan_id.clone(),
        level: cohort.level,
        students: cohort.students,
    }
}

pub(crate) fn student_group_to_dto(group: &StudentGroup) -> StudentGroupDto {
    StudentGroupDto {
        id: group.id.clone(),
        cohort_id: group.cohort_id.clone(),
        size: group.size,
    }
}
