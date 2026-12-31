use crate::institution::availability::resource_available;
use crate::institution::compatibility::{
    missing_required_tags, space_fits_enrollment,
};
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

    for tag in missing_required_tags(group, space) {
        violations.push(Violation::MissingRequiredTag {
            group_id: group.id.clone(),
            session_index: assignment.session_index,
            space_id: space.id.clone(),
            tag: tag.to_string(),
        });
    }
}
