use crate::temporal::week::Weekday;

use crate::api::error::ApiError;

pub(crate) fn parse_weekday(value: &str) -> Result<Weekday, ApiError> {
    match value.to_ascii_lowercase().as_str() {
        "monday" | "mon" => Ok(Weekday::Monday),
        "tuesday" | "tue" => Ok(Weekday::Tuesday),
        "wednesday" | "wed" => Ok(Weekday::Wednesday),
        "thursday" | "thu" => Ok(Weekday::Thursday),
        "friday" | "fri" => Ok(Weekday::Friday),
        "saturday" | "sat" => Ok(Weekday::Saturday),
        "sunday" | "sun" => Ok(Weekday::Sunday),
        _ => Err(ApiError::validation(
            "invalid_weekday",
            format!("día inválido: {value}"),
            "weekday",
        )),
    }
}
