use crate::institution::error::ModelError;
use crate::temporal::{DTime, Weekday};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AvailabilityWindow {
    pub weekday: Weekday,
    pub start: DTime,
    pub end: DTime,
}

impl AvailabilityWindow {
    pub fn new(weekday: Weekday, start: DTime, end: DTime) -> Result<Self, ModelError> {
        if start >= end {
            return Err(ModelError::InvalidAvailabilityWindow {
                resource: "availability",
                id: String::new(),
                weekday,
                start,
                end,
            });
        }

        Ok(Self {
            weekday,
            start,
            end,
        })
    }

    pub fn contains(&self, weekday: Weekday, start: DTime, end: DTime) -> bool {
        self.weekday == weekday && self.start <= start && end <= self.end
    }
}
