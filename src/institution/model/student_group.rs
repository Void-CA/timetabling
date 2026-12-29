use crate::institution::error::ModelError;

use super::identity::non_empty_id;

/// Conjunto atómico de estudiantes; unidad de conflicto de solape.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StudentGroup {
    pub id: String,
    pub cohort_id: String,
    pub size: u32,
}

impl StudentGroup {
    pub fn new(
        id: impl Into<String>,
        cohort_id: impl Into<String>,
        size: u32,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("student_group", id)?;

        if size == 0 {
            return Err(ModelError::ZeroGroupSize { group_id: id });
        }

        Ok(Self {
            id,
            cohort_id: cohort_id.into(),
            size,
        })
    }
}
