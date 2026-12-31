use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;
use crate::workspace::model::Workspace;

use super::calendar::ulsa_calendar;
use super::institution::ulsa_institution;
use super::plan::ulsa_plan;
use super::provenance::seed_provenance;

pub const DEFAULT_WORKSPACE_ID: &str = "default";

/// Configuración paramétrica inicial de ULSA para explorar la aplicación.
///
/// Es un seed editable en código, no una carga de datos externa.
pub fn ulsa_default_workspace() -> Workspace {
    let calendar = ulsa_calendar();
    let institution = ulsa_institution(calendar);
    let plan = ulsa_plan();
    let provenance = seed_provenance(&institution);

    Workspace::new(
        DEFAULT_WORKSPACE_ID,
        "ULSA — semana ejemplo",
        institution,
        plan,
    )
    .with_provenance(provenance)
}

/// Institución vacía con el calendario y perfil de sesiones predeterminados.
///
/// No contiene áreas, materias, planes, recursos ni asignaciones: es el punto
/// de partida para alimentar el modelo desde plantillas de adquisición.
pub fn blank_workspace() -> Workspace {
    let calendar = ulsa_calendar();
    let institution = Institution::builder(calendar)
        .build()
        .expect("la institución vacía con calendario por defecto es válida");
    let provenance = seed_provenance(&institution);

    Workspace::new(
        DEFAULT_WORKSPACE_ID,
        "Nueva institución",
        institution,
        WeeklyPlan::default(),
    )
    .with_provenance(provenance)
}
