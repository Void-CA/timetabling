use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationResponse {
    pub demand: DemandResponse,
    pub teacher_loads: Vec<TeacherLoadResponse>,
    pub coverage: Vec<GroupCoverageResponse>,
    pub occupancy: Vec<GroupOccupancyResponse>,
    pub space_utilization: Vec<SpaceUtilizationResponse>,
    pub teacher_utilization: Vec<TeacherUtilizationResponse>,
    pub slot_usage: Vec<SlotUsageResponse>,
    pub availability_bounds: AvailabilityBoundsResponse,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DemandResponse {
    pub required_sessions: usize,
    pub scheduled_sessions: usize,
    pub unplaced_sessions: usize,
    pub required_periods: u32,
    pub scheduled_periods: u32,
    pub unplaced_periods: u32,
    pub completion_ratio: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherLoadResponse {
    pub teacher_id: String,
    pub periods: u32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupCoverageResponse {
    pub group_id: String,
    pub subject_id: String,
    pub required_sessions: usize,
    pub scheduled_sessions: usize,
    pub unplaced_sessions: usize,
    pub required_periods: u32,
    pub scheduled_periods: u32,
    pub unplaced_periods: u32,
    pub completion_ratio: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupOccupancyResponse {
    pub group_id: String,
    pub subject_id: String,
    pub planned_students: u32,
    pub enrolled_students: Option<u32>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceUtilizationResponse {
    pub space_id: String,
    pub used_periods: u32,
    pub available_periods: u32,
    pub ratio: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherUtilizationResponse {
    pub teacher_id: String,
    pub used_periods: u32,
    pub available_periods: u32,
    pub ratio: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotUsageResponse {
    pub weekday: String,
    pub start: String,
    pub end: String,
    pub sessions: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityBoundsResponse {
    pub space_period_bound: u32,
    pub teacher_period_bound: u32,
    pub peak_space_bound: u32,
    pub peak_teacher_bound: u32,
}
