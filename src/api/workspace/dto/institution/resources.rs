use serde::{Deserialize, Serialize};

use super::AvailabilityWindowDto;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceDto {
    pub id: String,
    pub name: String,
    pub capacity: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub availability: Option<Vec<AvailabilityWindowDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub areas: Vec<String>,
    #[serde(default)]
    pub availability: Option<Vec<AvailabilityWindowDto>>,
    #[serde(default)]
    pub max_weekly_periods: Option<u32>,
}
