use serde::{Deserialize, Serialize};

use super::ReservedWindowDto;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporalResultsDto {
    pub blocks: Vec<TemporalBlockDto>,
    pub report: TemporalReportDto,
    pub active_days: Vec<TemporalDayViewDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporalBlockDto {
    pub start: String,
    pub end: String,
    pub kind: String,
    pub minutes: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporalReportDto {
    pub total_span_minutes: u32,
    pub temporal_capacity_minutes: u32,
    pub utilization: f32,
    pub break_minutes: u32,
    pub eating_break_minutes: u32,
    pub unavailable_minutes: u32,
    pub academic_blocks: usize,
    pub academic_windows: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporalDayViewDto {
    pub weekday: String,
    #[serde(default)]
    pub reserved: Vec<ReservedWindowDto>,
}
