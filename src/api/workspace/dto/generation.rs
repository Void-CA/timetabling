use serde::{Deserialize, Serialize};

use super::WorkspaceResponse;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateGroupsRequest {
    pub expected_revision: u64,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignRequest {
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
