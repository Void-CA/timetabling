use crate::institution::error::ModelError;

use super::{non_empty_id, non_empty_name};

/// Etiqueta organizativa (carrera/año).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cohort {
    pub id: String,
    pub name: String,
}

impl Cohort {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, ModelError> {
        let id = non_empty_id("cohort", id)?;
        let name = non_empty_name("cohort", &id, name)?;

        Ok(Self { id, name })
    }
}
