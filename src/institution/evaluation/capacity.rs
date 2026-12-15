use crate::institution::model::Institution;

use super::slots::{AcademicSlot, is_available};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CapacitySummary {
    pub required_periods: u32,
    pub scheduled_periods: u32,
    pub space_period_capacity: u32,
    pub teacher_period_capacity: u32,
    pub peak_space_capacity: u32,
    pub peak_teacher_capacity: u32,
}

pub(super) fn capacity_summary(
    institution: &Institution,
    slots: &[AcademicSlot],
    required_periods: u32,
    scheduled_periods: u32,
) -> CapacitySummary {
    let mut space_period_capacity = 0u32;
    let mut teacher_period_capacity = 0u32;
    let mut peak_space_capacity = 0u32;
    let mut peak_teacher_capacity = 0u32;

    for slot in slots {
        let spaces = institution
            .spaces
            .iter()
            .filter(|space| {
                is_available(
                    space.availability.as_deref(),
                    slot.weekday,
                    slot.start,
                    slot.end,
                )
            })
            .count() as u32;
        let teachers = institution
            .teachers
            .iter()
            .filter(|teacher| {
                is_available(
                    teacher.availability.as_deref(),
                    slot.weekday,
                    slot.start,
                    slot.end,
                )
            })
            .count() as u32;

        space_period_capacity += spaces;
        teacher_period_capacity += teachers;
        peak_space_capacity = peak_space_capacity.max(spaces);
        peak_teacher_capacity = peak_teacher_capacity.max(teachers);
    }

    CapacitySummary {
        required_periods,
        scheduled_periods,
        space_period_capacity,
        teacher_period_capacity,
        peak_space_capacity,
        peak_teacher_capacity,
    }
}
