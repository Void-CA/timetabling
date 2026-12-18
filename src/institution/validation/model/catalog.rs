use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::{AvailabilityWindow, Institution};

pub(super) fn validate_reserved_windows(institution: &Institution, errors: &mut Vec<ModelError>) {
    for window in institution.calendar.reserved() {
        if window.start >= window.end {
            errors.push(ModelError::InvalidReservedWindow {
                weekday: window.weekday,
                start: window.start,
                end: window.end,
            });
        }

        if window.purpose.trim().is_empty() {
            errors.push(ModelError::EmptyReservedPurpose {
                weekday: window.weekday,
                start: window.start,
                end: window.end,
            });
        }
    }
}

pub(super) fn validate_ids_and_names(institution: &Institution, errors: &mut Vec<ModelError>) {
    check_unique_ids(
        "area",
        institution.areas.iter().map(|area| area.id.as_str()),
        errors,
    );
    check_unique_ids(
        "subject",
        institution
            .subjects
            .iter()
            .map(|subject| subject.id.as_str()),
        errors,
    );
    check_unique_ids(
        "program",
        institution
            .programs
            .iter()
            .map(|program| program.id.as_str()),
        errors,
    );
    check_unique_ids(
        "study_plan",
        institution.study_plans.iter().map(|plan| plan.id.as_str()),
        errors,
    );
    check_unique_ids(
        "cohort",
        institution.cohorts.iter().map(|cohort| cohort.id.as_str()),
        errors,
    );
    check_unique_ids(
        "student_group",
        institution
            .student_groups
            .iter()
            .map(|group| group.id.as_str()),
        errors,
    );
    check_unique_ids(
        "space",
        institution.spaces.iter().map(|space| space.id.as_str()),
        errors,
    );
    check_unique_ids(
        "teacher",
        institution
            .teachers
            .iter()
            .map(|teacher| teacher.id.as_str()),
        errors,
    );
    check_unique_ids(
        "section",
        institution
            .sections
            .iter()
            .map(|section| section.id.as_str()),
        errors,
    );

    check_names(
        "area",
        &institution.areas,
        |area| (&area.id, &area.name),
        errors,
    );
    check_names(
        "subject",
        &institution.subjects,
        |subject| (&subject.id, &subject.name),
        errors,
    );
    check_names(
        "program",
        &institution.programs,
        |program| (&program.id, &program.name),
        errors,
    );
    check_names(
        "study_plan",
        &institution.study_plans,
        |plan| (&plan.id, &plan.name),
        errors,
    );
    check_names(
        "cohort",
        &institution.cohorts,
        |cohort| (&cohort.id, &cohort.name),
        errors,
    );
    check_names(
        "space",
        &institution.spaces,
        |space| (&space.id, &space.name),
        errors,
    );
    check_names(
        "teacher",
        &institution.teachers,
        |teacher| (&teacher.id, &teacher.name),
        errors,
    );
}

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

fn check_unique_ids<'a>(
    entity: &'static str,
    ids: impl Iterator<Item = &'a str>,
    errors: &mut Vec<ModelError>,
) {
    let mut seen = BTreeSet::new();

    for id in ids {
        if id.trim().is_empty() {
            errors.push(ModelError::EmptyId { entity });
        }

        if !seen.insert(id) {
            errors.push(ModelError::DuplicateId {
                entity,
                id: id.to_string(),
            });
        }
    }
}

fn check_names<T>(
    entity: &'static str,
    items: &[T],
    fields: impl Fn(&T) -> (&String, &String),
    errors: &mut Vec<ModelError>,
) {
    for item in items {
        let (id, name) = fields(item);

        if name.trim().is_empty() {
            errors.push(ModelError::EmptyName {
                entity,
                id: id.clone(),
            });
        }
    }
}

fn validate_availability(
    resource: &'static str,
    id: &str,
    availability: Option<&[AvailabilityWindow]>,
    errors: &mut Vec<ModelError>,
) {
    let Some(windows) = availability else {
        return;
    };

    for window in windows {
        if window.start >= window.end {
            errors.push(ModelError::InvalidAvailabilityWindow {
                resource,
                id: id.to_string(),
                weekday: window.weekday,
                start: window.start,
                end: window.end,
            });
        }
    }
}
