use crate::institution::model::{AvailabilityWindow, Institution};
use crate::temporal::{DTime, Weekday};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AcademicSlot {
    pub(crate) weekday: Weekday,
    pub(crate) start: DTime,
    pub(crate) end: DTime,
}

pub(super) fn usable_academic_slots(institution: &Institution) -> Vec<AcademicSlot> {
    let mut slots = Vec::new();

    for (weekday, day) in institution.calendar.days() {
        for block in day.academic_blocks() {
            let reserved = institution
                .calendar
                .reserved()
                .iter()
                .any(|window| window.overlaps(weekday, block.start(), block.end()));

            if !reserved {
                slots.push(AcademicSlot {
                    weekday,
                    start: block.start(),
                    end: block.end(),
                });
            }
        }
    }

    slots
}

pub(super) fn is_available(
    availability: Option<&[AvailabilityWindow]>,
    weekday: Weekday,
    start: DTime,
    end: DTime,
) -> bool {
    match availability {
        None => true,
        Some(windows) => windows
            .iter()
            .any(|window| window.contains(weekday, start, end)),
    }
}
