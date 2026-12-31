use serde::{Deserialize, Serialize};

use crate::institution::model::SpaceKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AreaDto {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectDto {
    pub id: String,
    pub name: String,
    pub area_id: String,
    #[serde(default = "default_weekly_periods")]
    pub weekly_periods: u32,
    #[serde(default)]
    pub required_kind: SpaceKind,
}

fn default_weekly_periods() -> u32 {
    4
}
