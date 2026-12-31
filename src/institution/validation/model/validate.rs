use crate::institution::error::ModelError;
use crate::institution::model::Institution;

use super::{catalog, curriculum, demands, groups, identity, reserved};

pub(crate) fn validate_model(institution: &Institution) -> Vec<ModelError> {
    let mut errors = Vec::new();

    if institution.calendar.is_empty() {
        errors.push(ModelError::EmptyCalendar);
    }

    if !(1..=3).contains(&institution.offer_term) {
        errors.push(ModelError::InvalidOfferTerm {
            offer_term: institution.offer_term,
        });
    }

    if institution.max_group_size == 0 {
        errors.push(ModelError::InvalidMaxGroupSize);
    }

    reserved::validate_reserved_windows(institution, &mut errors);
    identity::validate_ids_and_names(institution, &mut errors);
    catalog::validate_catalog(institution, &mut errors);
    curriculum::validate_curriculum(institution, &mut errors);
    demands::validate_demands(institution, &mut errors);
    groups::validate_groups(institution, &mut errors);

    errors
}
