use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};

pub const DEFAULT_PLAN_NAME: &str = "Plan vigente";
/// Años de todas las carreras de ULSA (1º a 5º).
pub const PROGRAM_YEARS: u32 = 5;
/// Cuatrimestres por año en los años 1 a 4.
pub const TERMS_PER_YEAR: u32 = 3;

/// Carrera con su plan de estudios activo.
///
/// Todas las carreras de ULSA tienen la misma estructura: 4 años con 3
/// cuatrimestres cada uno, más un único cuatrimestre en el 5º año (13 en total).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Program {
    pub id: String,
    pub name: String,
    #[serde(default = "default_plan_name")]
    pub plan_name: String,
}

fn default_plan_name() -> String {
    DEFAULT_PLAN_NAME.to_string()
}

impl Program {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        plan_name: impl Into<String>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("program", id)?;
        let name = non_empty_name("program", &id, name)?;

        Ok(Self {
            id,
            name,
            plan_name: plan_name.into().trim().to_string(),
        })
    }
}
