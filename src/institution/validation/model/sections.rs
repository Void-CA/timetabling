use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::Institution;

pub(super) fn validate_sections(institution: &Institution, errors: &mut Vec<ModelError>) {
    let group_ids: BTreeSet<&str> = institution
        .student_groups
        .iter()
        .map(|group| group.id.as_str())
        .collect();
    let teacher_ids: BTreeSet<&str> = institution
        .teachers
        .iter()
        .map(|teacher| teacher.id.as_str())
        .collect();
    let subject_ids: BTreeSet<&str> = institution
        .subjects
        .iter()
        .map(|subject| subject.id.as_str())
        .collect();

    for section in &institution.sections {
        if !subject_ids.contains(section.subject_id.as_str()) {
            errors.push(ModelError::UnknownSubject {
                section_id: section.id.clone(),
                subject_id: section.subject_id.clone(),
            });
        }

        let mut seen_groups = BTreeSet::new();

        for group_id in &section.student_group_ids {
            if !seen_groups.insert(group_id.as_str()) {
                errors.push(ModelError::DuplicateStudentGroup {
                    section_id: section.id.clone(),
                    group_id: group_id.clone(),
                });
            }

            if !group_ids.contains(group_id.as_str()) {
                errors.push(ModelError::UnknownStudentGroup {
                    section_id: section.id.clone(),
                    group_id: group_id.clone(),
                });
            }
        }

        if section.student_group_ids.is_empty() && section.irregular_students == 0 {
            errors.push(ModelError::EmptySectionEnrollment {
                section_id: section.id.clone(),
            });
        }

        if let Some(teacher_id) = &section.teacher_id
            && !teacher_ids.contains(teacher_id.as_str())
        {
            errors.push(ModelError::UnknownTeacher {
                section_id: section.id.clone(),
                teacher_id: teacher_id.clone(),
            });
        }

        if institution
            .session_policy
            .layout_for(section.weekly_periods)
            .is_none()
        {
            errors.push(ModelError::UnsupportedWeeklyPeriods {
                section_id: section.id.clone(),
                weekly_periods: section.weekly_periods,
            });
        }

        if let Some(layout) = &section.session_layout_override
            && !institution
                .session_policy
                .valid_override(section.weekly_periods, layout)
        {
            errors.push(ModelError::InvalidSessionLayoutOverride {
                section_id: section.id.clone(),
                weekly_periods: section.weekly_periods,
                layout: layout.clone(),
            });
        }
    }
}
