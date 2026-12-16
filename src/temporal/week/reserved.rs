use crate::temporal::DTime;

use super::weekday::Weekday;

/// Bloque reservado por la institución para actividades no académicas
/// (reuniones docentes, clubes, actividades extracurriculares, etc.).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReservedWindow {
    pub weekday: Weekday,
    pub start: DTime,
    pub end: DTime,
    pub purpose: String,
}

impl ReservedWindow {
    pub fn new(weekday: Weekday, start: DTime, end: DTime, purpose: impl Into<String>) -> Self {
        Self {
            weekday,
            start,
            end,
            purpose: purpose.into(),
        }
    }

    pub fn overlaps(&self, weekday: Weekday, start: DTime, end: DTime) -> bool {
        self.weekday == weekday && self.start < end && start < self.end
    }
}
