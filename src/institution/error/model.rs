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
    UnknownTeacherArea {
        teacher_id: String,
        area_id: String,
    },
    ZeroSpaceCapacity {
        space_id: String,
    },
    InvalidMaxGroupSize,
    InvalidSubjectPeriods {
        subject_id: String,
        weekly_periods: u32,
    },
    UnknownDemandSubject {
        subject_id: String,
    },
    EmptyDemandShift {
        subject_id: String,
    },
    DuplicateDemand {
        subject_id: String,
        shift: String,
    },
    InvalidDemandStudents {
        subject_id: String,
        shift: String,
    },
    UnknownSubject {
        group_id: String,
        subject_id: String,
    },
    UnknownTeacher {
        group_id: String,
        teacher_id: String,
    },
    EmptyGroupShift {
        group_id: String,
    },
    InvalidGroupStudents {
        group_id: String,
    },
    UnsupportedWeeklyPeriods {
        group_id: String,
        weekly_periods: u32,
    },
    InvalidSessionLayoutOverride {
        group_id: String,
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
}
