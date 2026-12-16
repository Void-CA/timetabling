use super::{DaySchedule, DayTemplate, TemplateError};

/// Plantilla temporal nombrada y reutilizable.
///
/// Conserva los parámetros (`template`) y su grilla derivada (`schedule`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayPattern {
    name: String,
    template: DayTemplate,
    schedule: DaySchedule,
}

impl DayPattern {
    pub fn new(name: impl Into<String>, template: DayTemplate) -> Result<Self, TemplateError> {
        let schedule = template.build()?;

        Ok(Self {
            name: name.into(),
            template,
            schedule,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn template(&self) -> &DayTemplate {
        &self.template
    }

    pub fn schedule(&self) -> &DaySchedule {
        &self.schedule
    }
}
