use std::collections::BTreeMap;
use std::fmt;

use crate::temporal::{DTime, DaySchedule};

/// Días habilitados por la institución.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    pub const ALL: [Weekday; 6] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
        }
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Bloque reservado por la institución para actividades no académicas
/// (reuniones docentes, clubes, actividades extracurriculares, etc.).
#[derive(Debug, Clone, PartialEq, Eq)]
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
