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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramDto {
    pub id: String,
    pub name: String,
    #[serde(default = "default_plan_name")]
    pub plan_name: String,
}

fn default_plan_name() -> String {
    "Plan vigente".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurriculumEntryDto {
    pub program_id: String,
    pub subject_id: String,
    #[serde(default = "default_year")]
    pub year: u32,
    #[serde(default = "default_term")]
    pub term: u32,
    #[serde(default)]
    pub prerequisites: Vec<String>,
}

fn default_year() -> u32 {
    1
}

fn default_term() -> u32 {
    1
}
