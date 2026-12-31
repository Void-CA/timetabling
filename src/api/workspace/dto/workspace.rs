use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    EvaluationResponse, InstitutionDto, ProvenanceRecordResponse, ScheduleEntryResponse,
    SpatialLayoutDto, TemporalResultsDto, ValidationResponse, WeeklyPlanDto,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceUpdateRequest {
    #[serde(default)]
    pub name: Option<String>,
    pub expected_revision: u64,
    pub parameters: WorkspaceParametersDto,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPeriodRequest {
    pub expected_revision: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceParametersDto {
    pub institution: InstitutionDto,
    pub plan: WeeklyPlanDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial_layout: Option<SpatialLayoutDto>,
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
