use crate::temporal::time::DTime;

use crate::api::error::ApiError;

pub(crate) fn parse_time(value: &str, field: &'static str) -> Result<DTime, ApiError> {
    let (hour, minutes) = value.split_once(':').ok_or_else(|| {
        ApiError::validation("invalid_time", "la hora debe tener formato HH:MM", field)
    })?;

    let hour = hour.parse::<u8>().map_err(|_| {
        ApiError::validation("invalid_time", format!("hora inválida: {value}"), field)
    })?;
    let minutes = minutes.parse::<u8>().map_err(|_| {
        ApiError::validation("invalid_time", format!("hora inválida: {value}"), field)
    })?;

    DTime::new(hour, minutes, 0)
        .map_err(|_| ApiError::validation("invalid_time", format!("hora inválida: {value}"), field))
}
