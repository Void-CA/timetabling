use crate::temporal::BlockKind;
use crate::temporal::template::{LunchPolicy, PauseStartWindow};
use crate::temporal::time::DTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PauseSpec {
    pub kind: BlockKind,
    pub minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub start: DTime,
    pub end: DTime,
    pub period_minutes: u32,
    pub group_size: u32,
    pub lunch_policy: LunchPolicy,
    pub lunch_window: PauseStartWindow,
    pub pauses: Vec<PauseSpec>,
}
