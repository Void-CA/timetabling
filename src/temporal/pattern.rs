use super::{DaySchedule, DayTemplate, TemplateError};

/// Jornada base reutilizable: parámetros y grilla derivada.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DayPattern {
    template: DayTemplate,
    schedule: DaySchedule,
}

impl DayPattern {
    pub fn new(template: DayTemplate) -> Result<Self, TemplateError> {
        let schedule = template.build()?;

        Ok(Self { template, schedule })
    }

    pub fn template(&self) -> &DayTemplate {
        &self.template
    }

    pub fn schedule(&self) -> &DaySchedule {
        &self.schedule
    }
}
