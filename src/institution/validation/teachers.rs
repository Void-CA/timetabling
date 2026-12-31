use std::collections::BTreeMap;

use crate::institution::compatibility::teacher_qualified_for_subject;
use crate::institution::model::{Group, Institution, Subject, Teacher};
use crate::institution::plan::SessionAssignment;

use super::resolved::ResolvedAssignment;
use super::violation::Violation;

pub(super) fn validate_group_teacher(
    group: &Group,
    assignment: &SessionAssignment,
    teacher: &Teacher,
    subjects: &BTreeMap<&str, &Subject>,
    first_teacher_by_group: &mut BTreeMap<String, String>,
    violations: &mut Vec<Violation>,
) {
    if let Some(expected) = &group.teacher_id
        && expected != &assignment.teacher_id
    {
        violations.push(Violation::FixedTeacherMismatch {
            group_id: group.id.clone(),
            session_index: assignment.session_index,
            expected: expected.clone(),
            actual: assignment.teacher_id.clone(),
        });
    }

    if let Some(first) = first_teacher_by_group.get(group.id.as_str()) {
        if first != &assignment.teacher_id {
            violations.push(Violation::TeacherInconsistent {
                group_id: group.id.clone(),
                first: first.clone(),
                second: assignment.teacher_id.clone(),
            });
        }
    } else {
        first_teacher_by_group.insert(group.id.clone(), assignment.teacher_id.clone());
    }

    if let Some(subject) = subjects.get(group.subject_id.as_str())
        && !teacher_qualified_for_subject(teacher, subject)
    {
        violations.push(Violation::TeacherNotQualified {
            teacher_id: teacher.id.clone(),
            subject_id: subject.id.clone(),
            area_id: subject.area_id.clone(),
        });
    }
}

pub(super) fn validate_teacher_load_caps(
    resolved_assignments: &[ResolvedAssignment],
    institution: &Institution,
    violations: &mut Vec<Violation>,
) {
    let mut loads: BTreeMap<&str, u32> = BTreeMap::new();

    for item in resolved_assignments {
        *loads.entry(item.teacher_id.as_str()).or_default() += item.periods;
    }

    for (teacher_id, periods) in loads {
        let Some(teacher) = institution.teacher(teacher_id) else {
            continue;
        };

        if let Some(limit) = teacher.max_weekly_periods
            && periods > limit
        {
            violations.push(Violation::TeacherLoadExceeded {
                teacher_id: teacher.id.clone(),
                periods,
                limit,
            });
        }
    }
}
