use crate::institution::validation::ResolvedAssignment;
use crate::temporal::{DTime, Weekday};

use super::slots::AcademicSlot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotUsage {
    pub weekday: Weekday,
    pub start: DTime,
    pub end: DTime,
    pub sessions: u32,
}

pub(super) fn slot_usage(
    slots: &[AcademicSlot],
    resolved_assignments: &[ResolvedAssignment],
) -> Vec<SlotUsage> {
    slots
        .iter()
        .map(|slot| {
            let sessions = resolved_assignments
                .iter()
                .filter(|item| {
                    item.weekday == slot.weekday && item.start < slot.end && slot.start < item.end
                })
                .count() as u32;

            SlotUsage {
                weekday: slot.weekday,
                start: slot.start,
                end: slot.end,
                sessions,
            }
        })
        .collect()
}
