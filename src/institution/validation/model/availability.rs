use crate::institution::error::ModelError;
use crate::institution::model::AvailabilityWindow;

pub(super) fn validate_availability(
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
