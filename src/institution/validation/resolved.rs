use crate::temporal::{DTime, Weekday};

#[derive(Debug)]
pub(crate) struct ResolvedAssignment {
    pub(crate) section_id: String,
    pub(crate) session_index: usize,
    pub(crate) weekday: Weekday,
    pub(crate) start: DTime,
    pub(crate) end: DTime,
    pub(crate) periods: u32,
    pub(crate) space_id: String,
    pub(crate) teacher_id: String,
    pub(crate) group_ids: Vec<String>,
}
