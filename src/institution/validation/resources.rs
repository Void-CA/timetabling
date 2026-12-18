use std::collections::BTreeMap;

use crate::institution::availability::resource_available;
use crate::institution::compatibility::{
    missing_required_tags, section_enrollment, space_fits_enrollment,
};
use crate::institution::model::{Section, Space, StudentGroup, Teacher};
use crate::institution::plan::SessionAssignment;

use super::span::SessionSpan;
use super::violation::Violation;

pub(super) fn validate_assignment_resources(
    section: &Section,
    assignment: &SessionAssignment,
    span: SessionSpan,
    space: &Space,
    teacher: &Teacher,
    groups: &BTreeMap<&str, &StudentGroup>,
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
            section_id: section.id.clone(),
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
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
        });
    }

    let enrollment = section_enrollment(section, groups);

    if !space_fits_enrollment(space, enrollment) {
        violations.push(Violation::SpaceTooSmall {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            space_id: space.id.clone(),
            enrollment,
            capacity: space.capacity,
        });
    }

    for tag in missing_required_tags(section, space) {
        violations.push(Violation::MissingRequiredTag {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            space_id: space.id.clone(),
            tag: tag.to_string(),
        });
    }
}
