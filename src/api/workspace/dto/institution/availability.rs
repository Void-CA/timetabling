use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityWindowDto {
    pub weekday: String,
    pub start: String,
    pub end: String,
}
