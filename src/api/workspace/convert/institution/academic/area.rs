use crate::api::error::ApiError;
use crate::institution::model::Area;

use super::super::error::model_error_to_api;
use crate::api::workspace::dto::AreaDto;

pub(crate) fn area_from_dto(dto: AreaDto) -> Result<Area, ApiError> {
    Area::new(dto.id, dto.name).map_err(model_error_to_api)
}

pub(crate) fn area_to_dto(area: &Area) -> AreaDto {
    AreaDto {
        id: area.id.clone(),
        name: area.name.clone(),
    }
}
