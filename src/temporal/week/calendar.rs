use std::collections::BTreeSet;

use crate::temporal::{DayPattern, DaySchedule};

use super::reserved::ReservedWindow;
use super::weekday::Weekday;

/// Calendario semanal: una jornada base aplicada a todos los días no excluidos.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WeekCalendar {
    pattern: DayPattern,
    excluded: BTreeSet<Weekday>,
    reserved: Vec<ReservedWindow>,
}

impl WeekCalendar {
    pub fn new(pattern: DayPattern, excluded: impl IntoIterator<Item = Weekday>) -> Self {
        Self {
            pattern,
            excluded: excluded.into_iter().collect(),
            reserved: Vec::new(),
        }
    }

    pub fn with_reserved(mut self, reserved: Vec<ReservedWindow>) -> Self {
        self.reserved = reserved;
        self
    }

    pub fn pattern(&self) -> &DayPattern {
        &self.pattern
    }

    pub fn is_excluded(&self, weekday: Weekday) -> bool {
        self.excluded.contains(&weekday)
    }

    pub fn is_empty(&self) -> bool {
        self.active_weekdays().next().is_none()
    }

    pub fn excluded_weekdays(&self) -> impl Iterator<Item = Weekday> + '_ {
        self.excluded.iter().copied()
    }

    pub fn active_weekdays(&self) -> impl Iterator<Item = Weekday> + '_ {
        Weekday::ALL
            .into_iter()
            .filter(|weekday| !self.excluded.contains(weekday))
    }

    pub fn day(&self, weekday: Weekday) -> Option<&DaySchedule> {
        if self.is_excluded(weekday) {
            None
        } else {
            Some(self.pattern.schedule())
        }
    }

    pub fn days(&self) -> impl Iterator<Item = (Weekday, &DaySchedule)> + '_ {
        self.active_weekdays()
            .map(|weekday| (weekday, self.pattern.schedule()))
    }

    pub fn reserved(&self) -> &[ReservedWindow] {
        &self.reserved
    }
}
