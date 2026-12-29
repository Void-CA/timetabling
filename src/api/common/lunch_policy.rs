use crate::temporal::template::LunchPolicy;
use crate::temporal::time::DTimeSpan;

use crate::api::error::ApiError;

pub(crate) fn parse_lunch_policy(value: Option<&str>) -> Result<LunchPolicy, ApiError> {
    match value.unwrap_or("always") {
        "always" => Ok(LunchPolicy::Always),
        "requiredFrom6Hours" | "atLeast6Hours" => {
            Ok(LunchPolicy::RequiredIfAtLeast(DTimeSpan::from_hours(6)))
        }
        "optional" => Ok(LunchPolicy::Optional),
        _ => Err(ApiError::validation(
            "invalid_lunch_policy",
            "la política de almuerzo debe ser always, requiredFrom6Hours u optional",
            "lunchPolicy",
        )),
    }
}
