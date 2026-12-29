use serde::Serialize;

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
