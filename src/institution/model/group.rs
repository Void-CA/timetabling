use crate::institution::error::ModelError;

use super::identity::non_empty_id;
use super::session_policy::SessionPolicy;
use super::space_kind::SpaceKind;

/// Grupo ofertado de una materia: la unidad programable y exportable de la oferta.
///
/// Reemplaza la antigua separación entre sección y grupo de estudiantes: el
/// grupo es un cupo de una materia en un turno, con su docente y sesiones.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Group {
    pub id: String,
    pub subject_id: String,
    #[serde(default = "default_group_year")]
    pub year: u32,
    #[serde(default)]
    pub shift: String,
    pub students: u32,
    pub weekly_periods: u32,
    pub teacher_id: Option<String>,
    #[serde(default)]
    pub required_kind: SpaceKind,
    /// Inscritos reales por grupo luego de la inscripción (fase de retorno).
    #[serde(default)]
    pub enrolled_students: Option<u32>,
    /// Excepción explícita al patrón institucional de sesiones.
    pub session_layout_override: Option<Vec<u32>>,
    /// Excepción explícita a la regla de días distintos para cargas > 3.
    pub allow_same_day_sessions: bool,
    pub exception_reason: Option<String>,
}

fn default_group_year() -> u32 {
    1
}

impl Group {
    pub fn new(
        id: impl Into<String>,
        subject_id: impl Into<String>,
        year: u32,
        shift: impl Into<String>,
        students: u32,
        weekly_periods: u32,
        teacher_id: Option<String>,
        required_kind: SpaceKind,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("group", id)?;

        Ok(Self {
            id,
            subject_id: subject_id.into(),
            year,
            shift: shift.into().trim().to_string(),
            students,
            weekly_periods,
            teacher_id,
            required_kind,
            enrolled_students: None,
            session_layout_override: None,
            allow_same_day_sessions: false,
            exception_reason: None,
        })
    }

    pub fn with_session_layout_override(mut self, layout: Vec<u32>) -> Self {
        self.session_layout_override = Some(layout);
        self
    }

    pub fn with_same_day_sessions(mut self, allowed: bool) -> Self {
        self.allow_same_day_sessions = allowed;
        self
    }

    pub fn with_exception_reason(mut self, reason: impl Into<String>) -> Self {
        self.exception_reason = Some(reason.into());
        self
    }

    pub fn session_layout_with(&self, policy: &SessionPolicy) -> Option<Vec<u32>> {
        policy.resolve_layout(self)
    }

    pub fn session_layout(&self) -> Option<Vec<u32>> {
        self.session_layout_with(&SessionPolicy::default())
    }
}
