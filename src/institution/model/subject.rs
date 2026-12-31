use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};
use super::space_kind::SpaceKind;

/// Materia del catálogo institucional con su carga semanal y requisitos de espacio.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub area_id: String,
    #[serde(default = "default_weekly_periods")]
    pub weekly_periods: u32,
    #[serde(default)]
    pub required_kind: SpaceKind,
}

fn default_weekly_periods() -> u32 {
    4
}

impl Subject {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        area_id: impl Into<String>,
        weekly_periods: u32,
        required_kind: SpaceKind,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("subject", id)?;
        let name = non_empty_name("subject", &id, name)?;

        Ok(Self {
            id,
            name,
            area_id: area_id.into(),
            weekly_periods,
            required_kind,
        })
    }
}
