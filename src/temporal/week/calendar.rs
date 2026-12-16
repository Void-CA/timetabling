use std::collections::BTreeMap;

use crate::temporal::{DayPattern, DaySchedule};

use super::reserved::ReservedWindow;
use super::weekday::Weekday;

/// Calendario semanal de patrones temporales nombrados y reservas institucionales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekCalendar {
    patterns: BTreeMap<String, DayPattern>,
    week: BTreeMap<Weekday, String>,
    reserved: Vec<ReservedWindow>,
}

impl WeekCalendar {
    pub fn new(patterns: BTreeMap<String, DayPattern>, week: BTreeMap<Weekday, String>) -> Self {
        Self {
            patterns,
            week,
            reserved: Vec::new(),
        }
    }

    pub fn from_patterns(
        patterns: impl IntoIterator<Item = DayPattern>,
        week: impl IntoIterator<Item = (Weekday, String)>,
    ) -> Self {
        Self::new(
            patterns
                .into_iter()
                .map(|pattern| (pattern.name().to_string(), pattern))
                .collect(),
            week.into_iter().collect(),
        )
    }

    pub fn with_reserved(mut self, reserved: Vec<ReservedWindow>) -> Self {
        self.reserved = reserved;
        self
    }

    pub fn is_empty(&self) -> bool {
        self.patterns.is_empty() || self.week.is_empty()
    }

    pub fn day(&self, weekday: Weekday) -> Option<&DaySchedule> {
        let name = self.week.get(&weekday)?;
        self.patterns.get(name).map(DayPattern::schedule)
    }

    pub fn days(&self) -> impl Iterator<Item = (Weekday, &DaySchedule)> {
        self.week.iter().filter_map(|(weekday, name)| {
            self.patterns
                .get(name)
                .map(|pattern| (*weekday, pattern.schedule()))
        })
    }

    pub fn pattern(&self, name: &str) -> Option<&DayPattern> {
        self.patterns.get(name)
    }

    pub fn pattern_for(&self, weekday: Weekday) -> Option<&DayPattern> {
        let name = self.week.get(&weekday)?;
        self.patterns.get(name)
    }

    pub fn patterns(&self) -> impl Iterator<Item = (&str, &DayPattern)> {
        self.patterns
            .iter()
            .map(|(name, pattern)| (name.as_str(), pattern))
    }

    pub fn week(&self) -> impl Iterator<Item = (Weekday, &str)> {
        self.week
            .iter()
            .map(|(weekday, name)| (*weekday, name.as_str()))
    }

    pub fn reserved(&self) -> &[ReservedWindow] {
        &self.reserved
    }
}
