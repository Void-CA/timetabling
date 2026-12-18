use std::collections::BTreeMap;

use crate::institution::availability::resource_available;
use crate::institution::model::Institution;
use crate::institution::validation::ResolvedAssignment;
use crate::temporal::{DTime, Weekday};

use super::ratio;
use super::slots::AcademicSlot;

#[derive(Debug, Clone, PartialEq)]
pub struct SpaceUtilization {
    pub space_id: String,
    pub used_periods: u32,
    pub available_periods: u32,
    pub ratio: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TeacherUtilization {
    pub teacher_id: String,
    pub used_periods: u32,
    pub available_periods: u32,
    pub ratio: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotUsage {
    pub weekday: Weekday,
    pub start: DTime,
    pub end: DTime,
    pub sessions: u32,
}

pub(super) fn space_utilization(
    institution: &Institution,
    resolved_assignments: &[ResolvedAssignment],
    slots: &[AcademicSlot],
) -> Vec<SpaceUtilization> {
    let mut used_by_space: BTreeMap<&str, u32> = BTreeMap::new();

    for item in resolved_assignments {
        *used_by_space.entry(item.space_id.as_str()).or_default() += item.periods;
    }

    let mut report: Vec<SpaceUtilization> = institution
        .spaces
        .iter()
        .map(|space| {
            let used_periods = used_by_space.get(space.id.as_str()).copied().unwrap_or(0);
            let available_periods = slots
                .iter()
                .filter(|slot| {
                    resource_available(
                        space.availability.as_deref(),
                        slot.weekday,
                        slot.start,
                        slot.end,
                    )
                })
                .count() as u32;

            SpaceUtilization {
                space_id: space.id.clone(),
                used_periods,
                available_periods,
                ratio: ratio(used_periods, available_periods),
            }
        })
        .collect();

    report.sort_by(|left, right| left.space_id.cmp(&right.space_id));
    report
}

pub(super) fn teacher_utilization(
    institution: &Institution,
    resolved_assignments: &[ResolvedAssignment],
    slots: &[AcademicSlot],
) -> Vec<TeacherUtilization> {
    let mut used_by_teacher: BTreeMap<&str, u32> = BTreeMap::new();

    for item in resolved_assignments {
        *used_by_teacher.entry(item.teacher_id.as_str()).or_default() += item.periods;
    }

    let mut report: Vec<TeacherUtilization> = institution
        .teachers
        .iter()
        .map(|teacher| {
            let used_periods = used_by_teacher
                .get(teacher.id.as_str())
                .copied()
                .unwrap_or(0);
            let available_periods = slots
                .iter()
                .filter(|slot| {
                    resource_available(
                        teacher.availability.as_deref(),
                        slot.weekday,
                        slot.start,
                        slot.end,
                    )
                })
                .count() as u32;

            TeacherUtilization {
                teacher_id: teacher.id.clone(),
                used_periods,
                available_periods,
                ratio: ratio(used_periods, available_periods),
            }
        })
        .collect();

    report.sort_by(|left, right| left.teacher_id.cmp(&right.teacher_id));
    report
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
