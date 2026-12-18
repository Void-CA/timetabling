use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceUpdateRequest {
    #[serde(default)]
    pub name: Option<String>,
    pub expected_revision: u64,
    pub parameters: WorkspaceParametersDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceParametersDto {
    pub institution: InstitutionDto,
    pub plan: WeeklyPlanDto,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceResponse {
    pub id: String,
    pub name: String,
    pub storage: String,
    pub revision: u64,
    pub provenance: BTreeMap<String, ProvenanceRecordResponse>,
    pub parameters: WorkspaceParametersDto,
    pub results: WorkspaceResultsDto,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceResultsDto {
    pub temporal: TemporalResultsDto,
    pub validation: ValidationResponse,
    pub schedule: Vec<ScheduleEntryResponse>,
    pub evaluation: EvaluationResponse,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionDto {
    pub calendar: CalendarDto,
    #[serde(default)]
    pub areas: Vec<AreaDto>,
    #[serde(default)]
    pub subjects: Vec<SubjectDto>,
    #[serde(default)]
    pub programs: Vec<ProgramDto>,
    #[serde(default)]
    pub study_plans: Vec<StudyPlanDto>,
    #[serde(default)]
    pub curriculum: Vec<CurriculumEntryDto>,
    #[serde(default)]
    pub cohorts: Vec<CohortDto>,
    #[serde(default)]
    pub student_groups: Vec<StudentGroupDto>,
    #[serde(default)]
    pub spaces: Vec<SpaceDto>,
    #[serde(default)]
    pub teachers: Vec<TeacherDto>,
    #[serde(default)]
    pub sections: Vec<SectionDto>,
    #[serde(default)]
    pub session_policy: SessionPolicyDto,
    #[serde(default)]
    pub load_policy: TeacherLoadPolicyDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramDto {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudyPlanDto {
    pub id: String,
    pub program_id: String,
    pub name: String,
    #[serde(default)]
    pub levels: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurriculumEntryDto {
    pub study_plan_id: String,
    pub level: u32,
    pub subject_id: String,
    pub weekly_periods: u32,
    #[serde(default)]
    pub required_tags: Vec<String>,
    #[serde(default)]
    pub split_by_group: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionLayoutRuleDto {
    pub weekly_periods: u32,
    pub layout: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionPolicyDto {
    #[serde(default = "default_layout_rules")]
    pub layout_rules: Vec<SessionLayoutRuleDto>,
    #[serde(default = "default_max_session_periods")]
    pub max_session_periods: u32,
    #[serde(default = "default_aligned_start_periods")]
    pub aligned_start_periods: Vec<u32>,
    #[serde(default = "default_allow_break_crossing")]
    pub allow_break_crossing: bool,
    #[serde(default)]
    pub allow_eating_break_crossing: bool,
    #[serde(default = "default_distinct_days_threshold")]
    pub distinct_days_threshold: Option<u32>,
}

impl Default for SessionPolicyDto {
    fn default() -> Self {
        Self {
            layout_rules: default_layout_rules(),
            max_session_periods: default_max_session_periods(),
            aligned_start_periods: default_aligned_start_periods(),
            allow_break_crossing: default_allow_break_crossing(),
            allow_eating_break_crossing: false,
            distinct_days_threshold: default_distinct_days_threshold(),
        }
    }
}

fn default_layout_rules() -> Vec<SessionLayoutRuleDto> {
    vec![
        SessionLayoutRuleDto {
            weekly_periods: 1,
            layout: vec![1],
        },
        SessionLayoutRuleDto {
            weekly_periods: 2,
            layout: vec![2],
        },
        SessionLayoutRuleDto {
            weekly_periods: 3,
            layout: vec![3],
        },
        SessionLayoutRuleDto {
            weekly_periods: 4,
            layout: vec![2, 2],
        },
        SessionLayoutRuleDto {
            weekly_periods: 5,
            layout: vec![3, 2],
        },
        SessionLayoutRuleDto {
            weekly_periods: 6,
            layout: vec![2, 2, 2],
        },
    ]
}

fn default_max_session_periods() -> u32 {
    3
}

fn default_aligned_start_periods() -> Vec<u32> {
    vec![2]
}

fn default_allow_break_crossing() -> bool {
    true
}

fn default_distinct_days_threshold() -> Option<u32> {
    Some(3)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarDto {
    pub pattern: DayPatternDto,
    #[serde(default)]
    pub excluded_weekdays: Vec<String>,
    #[serde(default)]
    pub reserved: Vec<ReservedWindowDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayPatternDto {
    pub start: String,
    pub end: String,
    pub period_minutes: u32,
    pub group_size: u32,
    #[serde(default = "default_lunch_policy")]
    pub lunch_policy: String,
    #[serde(default)]
    pub pauses: Vec<PauseDto>,
}

fn default_lunch_policy() -> String {
    "always".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PauseDto {
    pub kind: String,
    pub minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_window: Option<PauseStartWindowDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PauseStartWindowDto {
    pub earliest: String,
    pub latest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReservedWindowDto {
    pub weekday: String,
    pub start: String,
    pub end: String,
    pub purpose: String,
}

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
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityWindowDto {
    pub weekday: String,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceDto {
    pub id: String,
    pub name: String,
    pub capacity: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub availability: Option<Vec<AvailabilityWindowDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherDto {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub areas: Vec<String>,
    #[serde(default)]
    pub availability: Option<Vec<AvailabilityWindowDto>>,
    #[serde(default)]
    pub max_weekly_periods: Option<u32>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeacherLoadPolicyDto {
    #[serde(default = "default_recommended")]
    pub recommended_weekly_periods: u32,
    #[serde(default = "default_alert")]
    pub alert_after_weekly_periods: u32,
}

fn default_recommended() -> u32 {
    20
}

fn default_alert() -> u32 {
    30
}

impl Default for TeacherLoadPolicyDto {
    fn default() -> Self {
        Self {
            recommended_weekly_periods: default_recommended(),
            alert_after_weekly_periods: default_alert(),
        }
    }
}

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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationResponse {
    pub valid: bool,
    pub model_errors: Vec<String>,
    pub violations: Vec<String>,
    pub unplaced: Vec<UnplacedSessionResponse>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnplacedSessionResponse {
    pub section_id: String,
    pub session_index: usize,
    pub periods: u32,
}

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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationResponse {
    pub demand: DemandResponse,
    pub teacher_loads: Vec<TeacherLoadResponse>,
    pub teacher_group_preferences: Vec<TeacherGroupPreferenceResponse>,
    pub coverage: Vec<SectionCoverageResponse>,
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
pub struct TeacherGroupPreferenceResponse {
    pub teacher_id: String,
    pub student_group_id: String,
    pub subject_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionCoverageResponse {
    pub section_id: String,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvenanceRecordResponse {
    pub source: DataSourceResponse,
    pub confidence: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSourceResponse {
    pub kind: String,
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateGroupsRequest {
    pub expected_revision: u64,
    pub max_group_size: u32,
    #[serde(default)]
    pub group_counts: BTreeMap<String, u32>,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateSectionsRequest {
    pub expected_revision: u64,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedChangeResponse {
    pub action: String,
    pub entity: String,
    pub id: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationPreviewResponse {
    pub changes: Vec<ProjectedChangeResponse>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationResponse {
    pub dry_run: bool,
    pub preview: GenerationPreviewResponse,
    pub workspace: WorkspaceResponse,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRequestDto {
    pub expected_revision: u64,
    pub target: String,
    #[serde(default)]
    pub format: Option<String>,
    pub content: String,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub source_reference: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportIssueResponse {
    pub row: Option<usize>,
    pub column: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResponse {
    pub applied: bool,
    pub target: String,
    pub changes: Vec<ProjectedChangeResponse>,
    pub warnings: Vec<String>,
    pub errors: Vec<ImportIssueResponse>,
    pub workspace: WorkspaceResponse,
}
