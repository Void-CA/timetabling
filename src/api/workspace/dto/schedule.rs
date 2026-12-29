use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleEntryResponse {
    pub section_id: String,
    pub subject_id: Option<String>,
    pub session_index: usize,
    pub weekday: String,
    pub start: String,
    pub end: Option<String>,
    pub periods: Option<u32>,
    pub space_id: String,
    pub teacher_id: String,
    pub group_ids: Vec<String>,
}
