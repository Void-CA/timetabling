use serde::Serialize;

use super::change::ProjectedChange;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationPreview {
    pub changes: Vec<ProjectedChange>,
    pub warnings: Vec<String>,
}
