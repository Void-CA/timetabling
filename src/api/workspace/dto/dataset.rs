use serde::{Deserialize, Serialize};

use super::{ImportIssueResponse, ProjectedChangeResponse, WorkspaceResponse};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetFieldResponse {
    pub label: String,
    pub required: bool,
    pub help: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetSchemaResponse {
    pub id: String,
    pub title: String,
    pub description: String,
    pub entity: String,
    pub template_file: String,
    pub fields: Vec<DatasetFieldResponse>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetCatalogResponse {
    pub datasets: Vec<DatasetSchemaResponse>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetImportQuery {
    pub expected_revision: u64,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub file_name: Option<String>,
    #[serde(default)]
    pub source_reference: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetImportResponse {
    pub applied: bool,
    pub dataset: String,
    pub changes: Vec<ProjectedChangeResponse>,
    pub warnings: Vec<String>,
    pub errors: Vec<ImportIssueResponse>,
    pub workspace: WorkspaceResponse,
}
