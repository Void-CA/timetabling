use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::Institution;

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
