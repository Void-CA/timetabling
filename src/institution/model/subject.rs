use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub area_id: String,
}

impl Subject {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        area_id: impl Into<String>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("subject", id)?;
        let name = non_empty_name("subject", &id, name)?;

        Ok(Self {
            id,
            name,
            area_id: area_id.into(),
        })
    }
}
