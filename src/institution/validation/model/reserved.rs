use crate::institution::error::ModelError;
use crate::institution::model::Institution;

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
