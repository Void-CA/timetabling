use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};

/// Programa o unidad formativa superior (carrera, ciclo, nivel, etc.).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Program {
    pub id: String,
    pub name: String,
}

impl Program {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, ModelError> {
        let id = non_empty_id("program", id)?;
        let name = non_empty_name("program", &id, name)?;

        Ok(Self { id, name })
    }
}
