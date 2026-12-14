use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridRequest {
    pub start: String,
    pub end: String,
    pub period_minutes: u32,
    pub group_size: u32,
    #[serde(default)]
    pub lunch_policy: Option<String>,
    pub pauses: Vec<PauseRequest>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PauseRequest {
    pub kind: String,
    pub minutes: u32,
    #[serde(default)]
    pub start_window: Option<WindowRequest>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowRequest {
    pub earliest: String,
    pub latest: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GridResponse {
    pub blocks: Vec<BlockResponse>,
    pub report: GridReportResponse,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockResponse {
    pub start: String,
    pub end: String,
    pub kind: String,
    pub minutes: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GridReportResponse {
    pub total_span_minutes: u32,
    pub academic_capacity_minutes: u32,
    pub utilization: f32,
    pub break_minutes: u32,
    pub eating_break_minutes: u32,
    pub unavailable_minutes: u32,
    pub academic_blocks: usize,
    pub capacity_windows: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetResponse {
    pub id: String,
    pub name: String,
    pub start: String,
    pub end: String,
    pub period_minutes: u32,
    pub group_size: u32,
    pub lunch_policy: String,
    pub lunch_window: WindowResponse,
    pub pauses: Vec<PresetPauseResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetPauseResponse {
    pub kind: String,
    pub minutes: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowResponse {
    pub earliest: String,
    pub latest: String,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}
