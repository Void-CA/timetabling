use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyPlanDto {
    #[serde(default)]
    pub assignments: Vec<SessionAssignmentDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionAssignmentDto {
    pub section_id: String,
    pub session_index: usize,
    pub weekday: String,
    pub start: String,
    pub space_id: String,
    pub teacher_id: String,
}
