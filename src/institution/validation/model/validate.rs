use crate::institution::error::ModelError;
use crate::institution::model::Institution;

use super::academic;
use super::catalog;
use super::identity;
use super::reserved;
use super::sections;

pub(crate) fn validate_model(institution: &Institution) -> Vec<ModelError> {
    let mut errors = Vec::new();

    if institution.calendar.is_empty() {
        errors.push(ModelError::EmptyCalendar);
    }

    reserved::validate_reserved_windows(institution, &mut errors);
    identity::validate_ids_and_names(institution, &mut errors);
    catalog::validate_catalog(institution, &mut errors);
    academic::validate_academic(institution, &mut errors);
    sections::validate_sections(institution, &mut errors);

    errors
}
