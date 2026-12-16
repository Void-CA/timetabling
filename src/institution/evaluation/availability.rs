use crate::institution::availability::resource_available;
use crate::institution::model::Institution;

use super::slots::AcademicSlot;

/// Cota superior basada únicamente en disponibilidad de recursos.
///
/// No representa capacidad institucional: no considera demanda, compatibilidad,
/// capacidad física de aulas, cargas docentes ni distribución de sesiones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AvailabilityBoundSummary {
    pub space_period_bound: u32,
    pub teacher_period_bound: u32,
    pub peak_space_bound: u32,
    pub peak_teacher_bound: u32,
}

pub(super) fn availability_bounds(
    institution: &Institution,
    slots: &[AcademicSlot],
) -> AvailabilityBoundSummary {
    let mut space_period_bound = 0u32;
    let mut teacher_period_bound = 0u32;
    let mut peak_space_bound = 0u32;
    let mut peak_teacher_bound = 0u32;

    for slot in slots {
        let spaces = institution
            .spaces
            .iter()
            .filter(|space| {
                resource_available(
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
                resource_available(
                    teacher.availability.as_deref(),
                    slot.weekday,
                    slot.start,
                    slot.end,
                )
            })
            .count() as u32;

        space_period_bound += spaces;
        teacher_period_bound += teachers;
        peak_space_bound = peak_space_bound.max(spaces);
        peak_teacher_bound = peak_teacher_bound.max(teachers);
    }

    AvailabilityBoundSummary {
        space_period_bound,
        teacher_period_bound,
        peak_space_bound,
        peak_teacher_bound,
    }
}
