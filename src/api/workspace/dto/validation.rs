use serde::Serialize;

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
