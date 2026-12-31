use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::Institution;

use super::availability::validate_availability;

pub(super) fn validate_catalog(institution: &Institution, errors: &mut Vec<ModelError>) {
    let area_ids: BTreeSet<&str> = institution
        .areas
        .iter()
        .map(|area| area.id.as_str())
        .collect();

    for subject in &institution.subjects {
        if !area_ids.contains(subject.area_id.as_str()) {
            errors.push(ModelError::UnknownArea {
                subject_id: subject.id.clone(),
                area_id: subject.area_id.clone(),
            });
        }

        if institution
            .session_policy()
            .layout_for(subject.weekly_periods)
            .is_none()
        {
            errors.push(ModelError::InvalidSubjectPeriods {
                subject_id: subject.id.clone(),
                weekly_periods: subject.weekly_periods,
            });
        }
    }

    for space in &institution.spaces {
        if space.capacity == 0 {
            errors.push(ModelError::ZeroSpaceCapacity {
                space_id: space.id.clone(),
            });
        }

        validate_availability("space", &space.id, space.availability.as_deref(), errors);
    }

    for teacher in &institution.teachers {
        for area_id in &teacher.areas {
            if !area_ids.contains(area_id.as_str()) {
                errors.push(ModelError::UnknownTeacherArea {
                    teacher_id: teacher.id.clone(),
                    area_id: area_id.clone(),
                });
            }
        }

        validate_availability(
            "teacher",
            &teacher.id,
            teacher.availability.as_deref(),
            errors,
        );
    }
}
