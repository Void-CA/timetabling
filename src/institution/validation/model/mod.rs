mod academic;
mod catalog;
mod sections;

use crate::institution::error::ModelError;
use crate::institution::model::Institution;

pub(super) fn validate_model(institution: &Institution) -> Vec<ModelError> {
    let mut errors = Vec::new();

    if institution.calendar.is_empty() {
        errors.push(ModelError::EmptyCalendar);
    }

    catalog::validate_reserved_windows(institution, &mut errors);
    catalog::validate_ids_and_names(institution, &mut errors);
    catalog::validate_catalog(institution, &mut errors);
    academic::validate_academic(institution, &mut errors);
    sections::validate_sections(institution, &mut errors);

    errors
}
