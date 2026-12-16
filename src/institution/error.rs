use crate::temporal::{DTime, Weekday};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    EmptyCalendar,
    EmptyId {
        entity: &'static str,
    },
    EmptyName {
        entity: &'static str,
        id: String,
    },
    DuplicateId {
        entity: &'static str,
        id: String,
    },
    UnknownArea {
        subject_id: String,
        area_id: String,
    },
    UnknownCohort {
        group_id: String,
        cohort_id: String,
    },
    UnknownStudentGroup {
        section_id: String,
        group_id: String,
    },
    DuplicateStudentGroup {
        section_id: String,
        group_id: String,
    },
    UnknownSubject {
        section_id: String,
        subject_id: String,
    },
    UnknownTeacher {
        section_id: String,
        teacher_id: String,
    },
    UnknownTeacherArea {
        teacher_id: String,
        area_id: String,
    },
    ZeroGroupSize {
        group_id: String,
    },
    ZeroSpaceCapacity {
        space_id: String,
    },
    EmptySectionEnrollment {
        section_id: String,
    },
    UnsupportedWeeklyPeriods {
        section_id: String,
        weekly_periods: u32,
    },
    InvalidSessionLayoutOverride {
        section_id: String,
        weekly_periods: u32,
        layout: Vec<u32>,
    },
    InvalidAvailabilityWindow {
        resource: &'static str,
        id: String,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    InvalidReservedWindow {
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    EmptyReservedPurpose {
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    EmptyDayPatternName,
    UnknownDayPattern {
        weekday: Weekday,
        pattern: String,
    },
}
