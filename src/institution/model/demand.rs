/// Demanda esperada de estudiantes para una materia en un año y turno.
///
/// Es la entrada del generador de oferta: la universidad resuelve inscripción y
/// prerrequisitos; nosotros recibimos cuántos estudiantes cursarán la materia.
/// El cuatrimestre de la oferta es un dato global del período (`offer_term`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Demand {
    pub subject_id: String,
    #[serde(default = "default_year")]
    pub year: u32,
    #[serde(default)]
    pub shift: String,
    pub students: u32,
}

fn default_year() -> u32 {
    1
}

impl Demand {
    pub fn new(
        subject_id: impl Into<String>,
        year: u32,
        shift: impl Into<String>,
        students: u32,
    ) -> Self {
        Self {
            subject_id: subject_id.into(),
            year,
            shift: shift.into().trim().to_string(),
            students,
        }
    }
}
