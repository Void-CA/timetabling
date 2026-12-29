use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarDto {
    pub pattern: DayPatternDto,
    #[serde(default)]
    pub excluded_weekdays: Vec<String>,
    #[serde(default)]
    pub reserved: Vec<ReservedWindowDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayPatternDto {
    pub start: String,
    pub end: String,
    pub period_minutes: u32,
    pub group_size: u32,
    #[serde(default = "default_lunch_policy")]
    pub lunch_policy: String,
    #[serde(default)]
    pub pauses: Vec<PauseDto>,
}

fn default_lunch_policy() -> String {
    "always".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PauseDto {
    pub kind: String,
    pub minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_window: Option<PauseStartWindowDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PauseStartWindowDto {
    pub earliest: String,
    pub latest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReservedWindowDto {
    pub weekday: String,
    pub start: String,
    pub end: String,
    pub purpose: String,
}
