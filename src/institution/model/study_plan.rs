use crate::institution::error::ModelError;

use super::identity::{non_empty_id, non_empty_name};

/// Plan de estudios de un programa, con niveles genéricos y ordenados.
///
/// Los niveles son etiquetas libres ("1º año", "Semestre 1", "Ciclo básico");
/// su posición (base 1) es el nivel al que referencian las entradas
/// curriculares y las cohortes.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StudyPlan {
    pub id: String,
    pub program_id: String,
    pub name: String,
    #[serde(default)]
    pub levels: Vec<String>,
}

impl StudyPlan {
    pub fn new(
        id: impl Into<String>,
        program_id: impl Into<String>,
        name: impl Into<String>,
        levels: Vec<String>,
    ) -> Result<Self, ModelError> {
        let id = non_empty_id("study_plan", id)?;
        let name = non_empty_name("study_plan", &id, name)?;

        Ok(Self {
            id,
            program_id: program_id.into(),
            name,
            levels,
        })
    }

    pub fn level_name(&self, level: u32) -> Option<&str> {
        if level == 0 {
            return None;
        }

        self.levels.get((level - 1) as usize).map(String::as_str)
    }

    pub fn level_count(&self) -> u32 {
        self.levels.len() as u32
    }
}
