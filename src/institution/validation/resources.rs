use std::collections::BTreeMap;

use crate::institution::model::{Section, Space, StudentGroup, Teacher};
use crate::institution::plan::SessionAssignment;

use super::span::Span;
use super::violation::Violation;

pub(super) fn validate_assignment_resources(
    section: &Section,
    assignment: &SessionAssignment,
    span: Span,
    space: &Space,
    teacher: &Teacher,
    groups: &BTreeMap<&str, &StudentGroup>,
    violations: &mut Vec<Violation>,
) {
    if let Some(windows) = &teacher.availability
        && !windows
            .iter()
            .any(|window| window.contains(assignment.weekday, span.start, span.end))
    {
        violations.push(Violation::TeacherUnavailable {
            teacher_id: teacher.id.clone(),
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
        });
    }

    if let Some(windows) = &space.availability
        && !windows
            .iter()
            .any(|window| window.contains(assignment.weekday, span.start, span.end))
    {
        violations.push(Violation::SpaceUnavailable {
            space_id: space.id.clone(),
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
        });
    }

    let enrollment = section
        .student_group_ids
        .iter()
        .map(|group_id| groups.get(group_id.as_str()).map_or(0, |group| group.size))
        .sum::<u32>()
        + section.irregular_students;

    if space.capacity < enrollment {
        violations.push(Violation::SpaceTooSmall {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            space_id: space.id.clone(),
            enrollment,
            capacity: space.capacity,
        });
    }

    for tag in &section.required_tags {
        if !space.tags.contains(tag) {
            violations.push(Violation::MissingRequiredTag {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                space_id: space.id.clone(),
                tag: tag.clone(),
            });
        }
    }
}
