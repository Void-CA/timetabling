use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionDto {
    pub id: String,
    pub subject_id: String,
    #[serde(default)]
    pub student_group_ids: Vec<String>,
    #[serde(default)]
    pub irregular_students: u32,
    pub weekly_periods: u32,
    #[serde(default)]
    pub teacher_id: Option<String>,
    #[serde(default)]
    pub required_tags: Vec<String>,
    #[serde(default)]
    pub session_layout_override: Option<Vec<u32>>,
    #[serde(default)]
    pub allow_same_day_sessions: bool,
    #[serde(default)]
    pub exception_reason: Option<String>,
}
