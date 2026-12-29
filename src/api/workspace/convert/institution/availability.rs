use crate::api::common::{parse_time, parse_weekday};
use crate::api::error::ApiError;
use crate::institution::model::AvailabilityWindow;

use super::error::model_error_to_api;
use crate::api::workspace::dto::AvailabilityWindowDto;

pub(crate) fn availability_from_dto(
    dto: Option<Vec<AvailabilityWindowDto>>,
) -> Result<Option<Vec<AvailabilityWindow>>, ApiError> {
    let Some(windows) = dto else {
        return Ok(None);
    };

    let mut result = Vec::with_capacity(windows.len());

    for window in windows {
        result.push(
            AvailabilityWindow::new(
                parse_weekday(&window.weekday)?,
                parse_time(&window.start, "availability.start")?,
                parse_time(&window.end, "availability.end")?,
            )
            .map_err(model_error_to_api)?,
        );
    }

    Ok(Some(result))
}

pub(crate) fn availability_to_dto(
    windows: Option<&[AvailabilityWindow]>,
) -> Option<Vec<AvailabilityWindowDto>> {
    windows.map(|windows| {
        windows
            .iter()
            .map(|window| AvailabilityWindowDto {
                weekday: window.weekday.name().to_string(),
                start: window.start.to_string(),
                end: window.end.to_string(),
            })
            .collect()
    })
}
