/// Demanda esperada de estudiantes para una materia en un turno.
///
/// Es la entrada del generador de oferta: la universidad resuelve inscripción y
/// prerrequisitos; nosotros recibimos cuántos estudiantes cursarán la materia.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Demand {
    pub subject_id: String,
    #[serde(default)]
    pub shift: String,
    pub students: u32,
}

impl Demand {
    pub fn new(
        subject_id: impl Into<String>,
        shift: impl Into<String>,
        students: u32,
    ) -> Self {
        Self {
            subject_id: subject_id.into(),
            shift: shift.into().trim().to_string(),
            students,
        }
    }
}
