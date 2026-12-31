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
    EmptyProgramPlan {
        program_id: String,
    },

    UnknownCurriculumProgram {
        program_id: String,
        subject_id: String,
    },
    UnknownCurriculumSubject {
        program_id: String,
        subject_id: String,
    },
    DuplicateCurriculumEntry {
        program_id: String,
        subject_id: String,
    },
    InvalidCurriculumYear {
        program_id: String,
        subject_id: String,
        year: u32,
    },
    InvalidCurriculumTerm {
        program_id: String,
        subject_id: String,
        year: u32,
        term: u32,
    },
    UnknownPrerequisite {
        program_id: String,
        subject_id: String,
        prerequisite_id: String,
    },
    SelfPrerequisite {
        program_id: String,
        subject_id: String,
    },
    DuplicatePrerequisite {
        program_id: String,
        subject_id: String,
        prerequisite_id: String,
    },
    PrerequisiteCycle {
        program_id: String,
        path: Vec<String>,
    },
    ZeroSpaceCapacity {
        space_id: String,
    },
    InvalidOfferTerm {
        offer_term: u32,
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
    InvalidDemandYear {
        subject_id: String,
        year: u32,
        shift: String,
    },
    DuplicateDemand {
        subject_id: String,
        year: u32,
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
    InvalidGroupYear {
        group_id: String,
        year: u32,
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
