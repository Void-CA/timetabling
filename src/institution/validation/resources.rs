use crate::institution::availability::resource_available;
use crate::institution::compatibility::{space_fits_enrollment, space_matches_required_kind};
use crate::institution::model::{Group, Space, Teacher};
use crate::institution::plan::SessionAssignment;

use super::span::SessionSpan;
use super::violation::Violation;

pub(super) fn validate_assignment_resources(
    group: &Group,
    assignment: &SessionAssignment,
    span: SessionSpan,
    space: &Space,
    teacher: &Teacher,
    violations: &mut Vec<Violation>,
) {
    if !resource_available(
        teacher.availability.as_deref(),
        assignment.weekday,
        span.start,
        span.end,
    ) {
        violations.push(Violation::TeacherUnavailable {
            teacher_id: teacher.id.clone(),
            group_id: group.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
        });
    }

    if !resource_available(
        space.availability.as_deref(),
        assignment.weekday,
        span.start,
        span.end,
    ) {
        violations.push(Violation::SpaceUnavailable {
            space_id: space.id.clone(),
            group_id: group.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
        });
    }

    if !space_fits_enrollment(space, group.students) {
        violations.push(Violation::SpaceTooSmall {
            group_id: group.id.clone(),
            session_index: assignment.session_index,
            space_id: space.id.clone(),
            enrollment: group.students,
            capacity: space.capacity,
        });
    }

    if !space_matches_required_kind(space, group) {
        violations.push(Violation::SpaceKindMismatch {
            group_id: group.id.clone(),
            session_index: assignment.session_index,
            space_id: space.id.clone(),
            required_kind: group.required_kind,
            actual_kind: space.kind,
        });
    }
}
