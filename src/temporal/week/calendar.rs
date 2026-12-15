use std::collections::BTreeMap;

use crate::temporal::DaySchedule;

use super::reserved::ReservedWindow;
use super::weekday::Weekday;

/// Calendario semanal de patrones de día y reservas institucionales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekCalendar {
    days: BTreeMap<Weekday, DaySchedule>,
    reserved: Vec<ReservedWindow>,
}

impl WeekCalendar {
    pub fn new(days: BTreeMap<Weekday, DaySchedule>) -> Self {
        Self {
            days,
            reserved: Vec::new(),
        }
    }

    pub fn from_days(days: impl IntoIterator<Item = (Weekday, DaySchedule)>) -> Self {
        Self {
            days: days.into_iter().collect(),
            reserved: Vec::new(),
        }
    }

    pub fn with_reserved(mut self, reserved: Vec<ReservedWindow>) -> Self {
        self.reserved = reserved;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.days.is_empty()
    }

    pub fn day(&self, weekday: Weekday) -> Option<&DaySchedule> {
        self.days.get(&weekday)
    }

    pub fn days(&self) -> impl Iterator<Item = (Weekday, &DaySchedule)> {
        self.days.iter().map(|(weekday, day)| (*weekday, day))
    }

    pub fn reserved(&self) -> &[ReservedWindow] {
        &self.reserved
    }
}
