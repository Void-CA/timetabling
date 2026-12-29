use crate::api::error::ApiError;
use crate::institution::model::Subject;

use super::super::error::model_error_to_api;
use crate::api::workspace::dto::SubjectDto;

pub(crate) fn subject_from_dto(dto: SubjectDto) -> Result<Subject, ApiError> {
    Subject::new(dto.id, dto.name, dto.area_id).map_err(model_error_to_api)
}

pub(crate) fn subject_to_dto(subject: &Subject) -> SubjectDto {
    SubjectDto {
        id: subject.id.clone(),
        name: subject.name.clone(),
        area_id: subject.area_id.clone(),
    }
}
