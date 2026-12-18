use std::collections::BTreeSet;

/// Entrada de un plan de estudios: materia que se cursa en un nivel con sus
/// valores por defecto de oferta.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CurriculumEntry {
    pub study_plan_id: String,
    pub level: u32,
    pub subject_id: String,
    pub weekly_periods: u32,
    #[serde(default)]
    pub required_tags: BTreeSet<String>,
    #[serde(default)]
    pub split_by_group: bool,
}

impl CurriculumEntry {
    pub fn new(
        study_plan_id: impl Into<String>,
        level: u32,
        subject_id: impl Into<String>,
        weekly_periods: u32,
        required_tags: impl IntoIterator<Item = impl Into<String>>,
        split_by_group: bool,
    ) -> Self {
        Self {
            study_plan_id: study_plan_id.into(),
            level,
            subject_id: subject_id.into(),
            weekly_periods,
            required_tags: required_tags.into_iter().map(Into::into).collect(),
            split_by_group,
        }
    }
}
