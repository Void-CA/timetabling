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
    let cohort_ids: BTreeSet<&str> = institution
        .cohorts
        .iter()
        .map(|cohort| cohort.id.as_str())
        .collect();

    for subject in &institution.subjects {
        if !area_ids.contains(subject.area_id.as_str()) {
            errors.push(ModelError::UnknownArea {
                subject_id: subject.id.clone(),
                area_id: subject.area_id.clone(),
            });
        }
    }

    for group in &institution.student_groups {
        if group.size == 0 {
            errors.push(ModelError::ZeroGroupSize {
                group_id: group.id.clone(),
            });
        }

        if !cohort_ids.contains(group.cohort_id.as_str()) {
            errors.push(ModelError::UnknownCohort {
                group_id: group.id.clone(),
                cohort_id: group.cohort_id.clone(),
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
