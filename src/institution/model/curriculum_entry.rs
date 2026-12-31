use crate::institution::model::{PROGRAM_YEARS, TERMS_PER_YEAR};

/// Indica si una materia puede ubicarse en `(año, cuatrimestre)` de una malla ULSA.
///
/// Años 1–4 admiten cuatrimestres 1–3; el 5º año admite únicamente el 1º.
pub fn valid_curriculum_placement(year: u32, term: u32) -> bool {
    match year {
        1..=4 => (1..=TERMS_PER_YEAR).contains(&term),
        5 => term == 1,
        _ => false,
    }
}

/// Ubicación de una materia dentro del plan activo de una carrera.
///
/// `year` (1–5) y `term` (1–3) ubican la materia en la malla; `prerequisites`
/// lista materias del mismo plan que deben aprobarse antes. Las relaciones
/// forman un DAG por carrera; el dominio rechaza ciclos.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CurriculumEntry {
    pub program_id: String,
    pub subject_id: String,
    #[serde(default = "default_year")]
    pub year: u32,
    #[serde(default = "default_term")]
    pub term: u32,
    #[serde(default)]
    pub prerequisites: Vec<String>,
}

fn default_year() -> u32 {
    1
}

fn default_term() -> u32 {
    1
}

impl CurriculumEntry {
    pub fn new(
        program_id: impl Into<String>,
        subject_id: impl Into<String>,
        year: u32,
        term: u32,
        prerequisites: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program_id: program_id.into(),
            subject_id: subject_id.into(),
            year,
            term,
            prerequisites: prerequisites.into_iter().map(Into::into).collect(),
        }
    }
}

/// Total de cuatrimestres de una carrera ULSA (4 años × 3 + 1 del 5º año).
pub const TOTAL_TERMS: u32 = 4 * TERMS_PER_YEAR + 1;

const _: () = assert!(TOTAL_TERMS == 13);
const _: () = assert!(PROGRAM_YEARS == 5);
