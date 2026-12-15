use crate::temporal::{BlockKind, DTime, Weekday};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentRef {
    pub section_id: String,
    pub session_index: usize,
}

impl AssignmentRef {
    pub(super) fn new(section_id: &str, session_index: usize) -> Self {
        Self {
            section_id: section_id.to_string(),
            session_index,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnplacedSession {
    pub section_id: String,
    pub session_index: usize,
    pub periods: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlapKind {
    Teacher(String),
    Space(String),
    StudentGroup(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    UnknownSection {
        section_id: String,
    },
    InvalidSessionIndex {
        section_id: String,
        session_index: usize,
        session_count: usize,
    },
    DuplicateSession {
        section_id: String,
        session_index: usize,
    },
    UnknownSpace {
        section_id: String,
        session_index: usize,
        space_id: String,
    },
    UnknownTeacher {
        section_id: String,
        session_index: usize,
        teacher_id: String,
    },
    DayNotConfigured {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
    },
    InvalidStart {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
    },
    UnalignedStart {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
    },
    ForbiddenPause {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        kind: BlockKind,
        pause_start: DTime,
        pause_end: DTime,
    },
    NotEnoughDayLeft {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        periods: u32,
    },
    SameDaySessions {
        section_id: String,
        weekday: Weekday,
    },
    ReservedWindowOverlap {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
        reserved_start: DTime,
        reserved_end: DTime,
        purpose: String,
    },
    Overlap {
        kind: OverlapKind,
        weekday: Weekday,
        first: AssignmentRef,
        second: AssignmentRef,
    },
    TeacherUnavailable {
        teacher_id: String,
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    SpaceUnavailable {
        space_id: String,
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    SpaceTooSmall {
        section_id: String,
        session_index: usize,
        space_id: String,
        enrollment: u32,
        capacity: u32,
    },
    MissingRequiredTag {
        section_id: String,
        session_index: usize,
        space_id: String,
        tag: String,
    },
    TeacherNotQualified {
        teacher_id: String,
        subject_id: String,
        area_id: String,
    },
    FixedTeacherMismatch {
        section_id: String,
        session_index: usize,
        expected: String,
        actual: String,
    },
    TeacherInconsistent {
        section_id: String,
        first: String,
        second: String,
    },
    TeacherLoadExceeded {
        teacher_id: String,
        periods: u32,
        limit: u32,
    },
}
