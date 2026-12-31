use serde::{Deserialize, Serialize};

use crate::institution::model::SpaceKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemandDto {
    pub subject_id: String,
    #[serde(default = "default_year")]
    pub year: u32,
    #[serde(default)]
    pub shift: String,
    pub students: u32,
}

fn default_year() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupDto {
    pub id: String,
    pub subject_id: String,
    #[serde(default = "default_year")]
    pub year: u32,
    #[serde(default)]
    pub shift: String,
    pub students: u32,
    pub weekly_periods: u32,
    #[serde(default)]
    pub teacher_id: Option<String>,
    #[serde(default)]
    pub required_kind: SpaceKind,
    #[serde(default)]
    pub enrolled_students: Option<u32>,
    #[serde(default)]
    pub session_layout_override: Option<Vec<u32>>,
    #[serde(default)]
    pub allow_same_day_sessions: bool,
    #[serde(default)]
    pub exception_reason: Option<String>,
}
