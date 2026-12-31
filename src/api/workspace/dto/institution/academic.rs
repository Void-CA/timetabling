use serde::{Deserialize, Serialize};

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
    pub required_tags: Vec<String>,
}

fn default_weekly_periods() -> u32 {
    4
}
