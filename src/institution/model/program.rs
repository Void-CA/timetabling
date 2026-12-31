use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};

pub const DEFAULT_PLAN_NAME: &str = "Plan vigente";
pub const DEFAULT_TERM_LABEL: &str = "Cuatrimestre";
pub const DEFAULT_TERM_COUNT: u32 = 10;

/// Carrera con su plan de estudios activo.
///
/// El plan activo define la etiqueta de sus períodos ("Cuatrimestre" o
/// "Semestre") y la cantidad de niveles de la malla curricular.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Program {
    pub id: String,
    pub name: String,
    #[serde(default = "default_plan_name")]
    pub plan_name: String,
    #[serde(default = "default_term_label")]
    pub term_label: String,
    #[serde(default = "default_term_count")]
    pub term_count: u32,
}

fn default_plan_name() -> String {
    DEFAULT_PLAN_NAME.to_string()
}

fn default_term_label() -> String {
    DEFAULT_TERM_LABEL.to_string()
}

fn default_term_count() -> u32 {
    DEFAULT_TERM_COUNT
}

impl Program {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        plan_name: impl Into<String>,
        term_label: impl Into<String>,
        term_count: u32,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("program", id)?;
        let name = non_empty_name("program", &id, name)?;

        Ok(Self {
            id,
            name,
            plan_name: plan_name.into().trim().to_string(),
            term_label: term_label.into().trim().to_string(),
            term_count,
        })
    }
}
