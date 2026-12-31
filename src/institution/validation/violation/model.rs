use crate::institution::model::SpaceKind;
use crate::temporal::{BlockKind, DTime, Weekday};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentRef {
    pub group_id: String,
    pub session_index: usize,
}

impl AssignmentRef {
    pub(crate) fn new(group_id: &str, session_index: usize) -> Self {
        Self {
            group_id: group_id.to_string(),
            session_index,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnplacedSession {
    pub group_id: String,
    pub session_index: usize,
    pub periods: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlapKind {
    Teacher(String),
    Space(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    UnknownGroup {
        group_id: String,
    },
    InvalidSessionIndex {
        group_id: String,
        session_index: usize,
        session_count: usize,
    },
    DuplicateSession {
        group_id: String,
        session_index: usize,
    },
    UnknownSpace {
        group_id: String,
        session_index: usize,
        space_id: String,
    },
    UnknownTeacher {
        group_id: String,
        session_index: usize,
        teacher_id: String,
    },
    DayNotConfigured {
        group_id: String,
        session_index: usize,
        weekday: Weekday,
    },
    InvalidStart {
        group_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
    },
    UnalignedStart {
        group_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
    },
    ForbiddenPause {
        group_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        kind: BlockKind,
        pause_start: DTime,
        pause_end: DTime,
    },
    NotEnoughDayLeft {
        group_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        periods: u32,
    },
    SameDaySessions {
        group_id: String,
        weekday: Weekday,
    },
    ReservedWindowOverlap {
        group_id: String,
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
        group_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    SpaceUnavailable {
        space_id: String,
        group_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    SpaceTooSmall {
        group_id: String,
        session_index: usize,
        space_id: String,
        enrollment: u32,
        capacity: u32,
    },
    SpaceKindMismatch {
        group_id: String,
        session_index: usize,
        space_id: String,
        required_kind: SpaceKind,
        actual_kind: SpaceKind,
    },
    TeacherNotQualified {
        teacher_id: String,
        subject_id: String,
        area_id: String,
    },
    FixedTeacherMismatch {
        group_id: String,
        session_index: usize,
        expected: String,
        actual: String,
    },
    TeacherInconsistent {
        group_id: String,
        first: String,
        second: String,
    },
    TeacherLoadExceeded {
        teacher_id: String,
        periods: u32,
        limit: u32,
    },
}
