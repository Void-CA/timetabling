use std::collections::{BTreeMap, BTreeSet};

use crate::institution::model::{Institution, Section, Space, StudentGroup, Subject, Teacher};
use crate::institution::plan::WeeklyPlan;

use super::resolved::ResolvedAssignment;
use super::resources::validate_assignment_resources;
use super::span::{push_session_span_violation, resolve_session_span};
use super::teachers::validate_section_teacher;
use super::violation::Violation;

pub(super) fn validate_assignments(
    institution: &Institution,
    plan: &WeeklyPlan,
    violations: &mut Vec<Violation>,
) -> Vec<ResolvedAssignment> {
    let sections: BTreeMap<&str, &Section> = institution
        .sections
        .iter()
        .map(|section| (section.id.as_str(), section))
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
    let groups: BTreeMap<&str, &StudentGroup> = institution
        .student_groups
        .iter()
        .map(|group| (group.id.as_str(), group))
        .collect();

    let mut resolved_assignments = Vec::new();
    let mut first_teacher_by_section: BTreeMap<String, String> = BTreeMap::new();
    let mut seen = BTreeSet::new();

    for assignment in plan.assignments() {
        let Some(section) = sections.get(assignment.section_id.as_str()) else {
            // El error de sección desconocida ya se reporta en collect_unplaced.
            continue;
        };

        let Some(layout) = section.session_layout_with(&institution.session_policy) else {
            continue;
        };

        if assignment.session_index >= layout.len() {
            continue;
        }

        if !seen.insert((section.id.as_str(), assignment.session_index)) {
            continue;
        }

        let periods = layout[assignment.session_index];

        let Some(teacher) = teachers.get(assignment.teacher_id.as_str()).copied() else {
            violations.push(Violation::UnknownTeacher {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                teacher_id: assignment.teacher_id.clone(),
            });
            continue;
        };

        let Some(space) = spaces.get(assignment.space_id.as_str()).copied() else {
            violations.push(Violation::UnknownSpace {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                space_id: assignment.space_id.clone(),
            });
            continue;
        };

        validate_section_teacher(
            section,
            assignment,
            teacher,
            &subjects,
            &mut first_teacher_by_section,
            violations,
        );

        let span = match resolve_session_span(
            &institution.calendar,
            &institution.session_policy,
            assignment.weekday,
            assignment.start,
            periods,
        ) {
            Ok(span) => span,
            Err(error) => {
                push_session_span_violation(section, assignment, periods, error, violations);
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
                section_id: section.id.clone(),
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

        validate_assignment_resources(
            section, assignment, span, space, teacher, &groups, violations,
        );

        resolved_assignments.push(ResolvedAssignment {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
            periods,
            space_id: assignment.space_id.clone(),
            teacher_id: assignment.teacher_id.clone(),
            group_ids: section.student_group_ids.clone(),
        });
    }

    resolved_assignments
}
