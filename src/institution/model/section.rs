use std::collections::BTreeSet;

use crate::institution::error::ModelError;

use super::non_empty_id;
use super::session_policy::{session_layout, valid_session_layout_override};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Section {
    pub id: String,
    pub subject_id: String,
    pub student_group_ids: Vec<String>,
    pub irregular_students: u32,
    pub weekly_periods: u32,
    pub teacher_id: Option<String>,
    pub required_tags: BTreeSet<String>,
    /// Excepción explícita al patrón institucional de sesiones.
    pub session_layout_override: Option<Vec<u32>>,
    /// Excepción explícita a la regla de días distintos para cargas > 3.
    pub allow_same_day_sessions: bool,
    pub exception_reason: Option<String>,
}

impl Section {
    pub fn new(
        id: impl Into<String>,
        subject_id: impl Into<String>,
        student_group_ids: Vec<String>,
        irregular_students: u32,
        weekly_periods: u32,
        teacher_id: Option<String>,
        required_tags: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("section", id)?;
        let subject_id = subject_id.into();

        if session_layout(weekly_periods).is_none() {
            return Err(ModelError::UnsupportedWeeklyPeriods {
                section_id: id,
                weekly_periods,
            });
        }

        if student_group_ids.is_empty() && irregular_students == 0 {
            return Err(ModelError::EmptySectionEnrollment { section_id: id });
        }

        Ok(Self {
            id,
            subject_id,
            student_group_ids,
            irregular_students,
            weekly_periods,
            teacher_id,
            required_tags: required_tags.into_iter().map(Into::into).collect(),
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

    /// Cantidad de períodos de cada sesión semanal.
    ///
    /// Usa el override de la sección si existe; si el override no es válido,
    /// devuelve `None` para que el validador lo reporte.
    pub fn session_layout(&self) -> Option<Vec<u32>> {
        match &self.session_layout_override {
            Some(layout) => {
                if valid_session_layout_override(self.weekly_periods, layout) {
                    Some(layout.clone())
                } else {
                    None
                }
            }
            None => session_layout(self.weekly_periods).map(|items| items.to_vec()),
        }
    }
}
