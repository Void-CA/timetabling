/// Ubicación de una materia dentro del plan activo de una carrera.
///
/// `level` es el nivel (cuatrimestre o semestre, base 1) y `prerequisites`
/// lista materias del mismo plan que deben aprobarse antes. Las relaciones
/// forman un DAG por carrera; el dominio rechaza ciclos.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CurriculumEntry {
    pub program_id: String,
    pub subject_id: String,
    #[serde(default)]
    pub level: u32,
    #[serde(default)]
    pub prerequisites: Vec<String>,
}

impl CurriculumEntry {
    pub fn new(
        program_id: impl Into<String>,
        subject_id: impl Into<String>,
        level: u32,
        prerequisites: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program_id: program_id.into(),
            subject_id: subject_id.into(),
            level,
            prerequisites: prerequisites.into_iter().map(Into::into).collect(),
        }
    }
}
