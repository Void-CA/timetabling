use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};

/// Etiqueta organizativa (carrera/año) con vínculo opcional a un plan de estudios.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cohort {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub study_plan_id: Option<String>,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub students: Option<u32>,
}

impl Cohort {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, ModelError> {
        let id = non_empty_id("cohort", id)?;
        let name = non_empty_name("cohort", &id, name)?;

        Ok(Self {
            id,
            name,
            study_plan_id: None,
            level: None,
            students: None,
        })
    }

    pub fn with_study_plan(mut self, study_plan_id: impl Into<String>, level: u32) -> Self {
        self.study_plan_id = Some(study_plan_id.into());
        self.level = Some(level);
        self
    }

    pub fn with_students(mut self, students: u32) -> Self {
        self.students = Some(students);
        self
    }
}
