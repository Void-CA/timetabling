use serde::{Deserialize, Serialize};

use super::{ProjectedChangeResponse, WorkspaceResponse};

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
