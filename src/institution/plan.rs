use crate::temporal::{DTime, Weekday};

/// Asignación concreta de una sesión de un grupo.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SessionAssignment {
    pub group_id: String,
    pub session_index: usize,
    pub weekday: Weekday,
    pub start: DTime,
    pub space_id: String,
    pub teacher_id: String,
}

impl SessionAssignment {
    pub fn new(
        group_id: impl Into<String>,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        space_id: impl Into<String>,
        teacher_id: impl Into<String>,
    ) -> Self {
        Self {
            group_id: group_id.into(),
            session_index,
            weekday,
            start,
            space_id: space_id.into(),
            teacher_id: teacher_id.into(),
        }
    }
}

/// Planificación semanal propuesta.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WeeklyPlan {
    assignments: Vec<SessionAssignment>,
}

impl WeeklyPlan {
    pub fn new(assignments: Vec<SessionAssignment>) -> Self {
        Self { assignments }
    }

    pub fn assignments(&self) -> &[SessionAssignment] {
        &self.assignments
    }
}

impl From<Vec<SessionAssignment>> for WeeklyPlan {
    fn from(assignments: Vec<SessionAssignment>) -> Self {
        Self::new(assignments)
    }
}
