use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;

/// Unidad de trabajo de la aplicación: institución base + plan semanal activo.
///
/// Los escenarios y la persistencia se incorporarán en esta misma capa.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub institution: Institution,
    pub plan: WeeklyPlan,
}

impl Workspace {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        institution: Institution,
        plan: WeeklyPlan,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            institution,
            plan,
        }
    }
}
