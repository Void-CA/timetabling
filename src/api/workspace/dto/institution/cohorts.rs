use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CohortDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub study_plan_id: Option<String>,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub students: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentGroupDto {
    pub id: String,
    pub cohort_id: String,
    pub size: u32,
}
