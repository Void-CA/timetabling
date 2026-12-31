use std::collections::{BTreeMap, BTreeSet};

use crate::institution::model::{Group, Institution, Space, Subject, Teacher};
use crate::institution::plan::WeeklyPlan;

use super::resolved::ResolvedAssignment;
use super::resources::validate_assignment_resources;
use super::span::{push_session_span_violation, resolve_session_span};
use super::teachers::validate_group_teacher;
use super::violation::Violation;

pub(super) fn validate_assignments(
    institution: &Institution,
    plan: &WeeklyPlan,
    violations: &mut Vec<Violation>,
) -> Vec<ResolvedAssignment> {
    let groups: BTreeMap<&str, &Group> = institution
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group))
        .collect();
    let subjects: BTreeMap<&str, &Subject> = institution
        .subjects
        .iter()
        .map(|subject| (subject.id.as_str(), subject))
        .collect();
    let spaces: BTreeMap<&str, &Space> = institution
        .spaces
        .iter()
        .map(|space| (space.id.as_str(), space))
        .collect();
    let teachers: BTreeMap<&str, &Teacher> = institution
        .teachers
        .iter()
        .map(|teacher| (teacher.id.as_str(), teacher))
        .collect();
    let policy = institution.session_policy();

    let mut resolved_assignments = Vec::new();
    let mut first_teacher_by_group: BTreeMap<String, String> = BTreeMap::new();
    let mut seen = BTreeSet::new();

    for assignment in plan.assignments() {
        let Some(group) = groups.get(assignment.group_id.as_str()) else {
            // El grupo desconocido ya se reporta en collect_unplaced.
            continue;
        };

        let Some(layout) = group.session_layout_with(&policy) else {
            continue;
        };

        if assignment.session_index >= layout.len() {
            continue;
        }

        if !seen.insert((group.id.as_str(), assignment.session_index)) {
            continue;
        }

        let periods = layout[assignment.session_index];

        let Some(teacher) = teachers.get(assignment.teacher_id.as_str()).copied() else {
            violations.push(Violation::UnknownTeacher {
                group_id: group.id.clone(),
                session_index: assignment.session_index,
                teacher_id: assignment.teacher_id.clone(),
            });
            continue;
        };

        let Some(space) = spaces.get(assignment.space_id.as_str()).copied() else {
            violations.push(Violation::UnknownSpace {
                group_id: group.id.clone(),
                session_index: assignment.session_index,
                space_id: assignment.space_id.clone(),
            });
            continue;
        };

        validate_group_teacher(
            group,
            assignment,
            teacher,
            &subjects,
            &mut first_teacher_by_group,
            violations,
        );

        let span = match resolve_session_span(
            &institution.calendar,
            &policy,
            assignment.weekday,
            assignment.start,
            periods,
        ) {
            Ok(span) => span,
            Err(error) => {
                push_session_span_violation(group, assignment, periods, error, violations);
                continue;
            }
        };

        if let Some(reserved) = institution
            .calendar
            .reserved()
            .iter()
            .find(|window| window.overlaps(assignment.weekday, span.start, span.end))
        {
            violations.push(Violation::ReservedWindowOverlap {
                group_id: group.id.clone(),
                session_index: assignment.session_index,
                weekday: assignment.weekday,
                start: span.start,
                end: span.end,
                reserved_start: reserved.start,
                reserved_end: reserved.end,
                purpose: reserved.purpose.clone(),
            });
            continue;
        }

        validate_assignment_resources(group, assignment, span, space, teacher, violations);

        resolved_assignments.push(ResolvedAssignment {
            group_id: group.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
            periods,
            space_id: assignment.space_id.clone(),
            teacher_id: assignment.teacher_id.clone(),
        });
    }

    resolved_assignments
}
