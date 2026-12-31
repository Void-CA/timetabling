use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::Institution;
use crate::institution::model::PROGRAM_YEARS;

pub(super) fn validate_groups(institution: &Institution, errors: &mut Vec<ModelError>) {
    let subject_ids: BTreeSet<&str> = institution
        .subjects
        .iter()
        .map(|subject| subject.id.as_str())
        .collect();
    let teacher_ids: BTreeSet<&str> = institution
        .teachers
        .iter()
        .map(|teacher| teacher.id.as_str())
        .collect();
    let policy = institution.session_policy();

    for group in &institution.groups {
        if !subject_ids.contains(group.subject_id.as_str()) {
            errors.push(ModelError::UnknownSubject {
                group_id: group.id.clone(),
                subject_id: group.subject_id.clone(),
            });
        }

        if group.year == 0 || group.year > PROGRAM_YEARS {
            errors.push(ModelError::InvalidGroupYear {
                group_id: group.id.clone(),
                year: group.year,
            });
        }

        if group.shift.trim().is_empty() {
            errors.push(ModelError::EmptyGroupShift {
                group_id: group.id.clone(),
            });
        }

        if group.students == 0 {
            errors.push(ModelError::InvalidGroupStudents {
                group_id: group.id.clone(),
            });
        }

        if let Some(teacher_id) = &group.teacher_id
            && !teacher_ids.contains(teacher_id.as_str())
        {
            errors.push(ModelError::UnknownTeacher {
                group_id: group.id.clone(),
                teacher_id: teacher_id.clone(),
            });
        }

        if policy.layout_for(group.weekly_periods).is_none() {
            errors.push(ModelError::UnsupportedWeeklyPeriods {
                group_id: group.id.clone(),
                weekly_periods: group.weekly_periods,
            });
        }

        if let Some(layout) = &group.session_layout_override
            && !policy.valid_override(group.weekly_periods, layout)
        {
            errors.push(ModelError::InvalidSessionLayoutOverride {
                group_id: group.id.clone(),
                weekly_periods: group.weekly_periods,
                layout: layout.clone(),
            });
        }
    }
}
