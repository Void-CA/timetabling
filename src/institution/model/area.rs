use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};

/// Área de conocimiento. Las materias se agrupan bajo un área principal.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Area {
    pub id: String,
    pub name: String,
}

impl Area {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, ModelError> {
        let id = non_empty_id("area", id)?;
        let name = non_empty_name("area", &id, name)?;

        Ok(Self { id, name })
    }
}
