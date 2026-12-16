use crate::institution::model::AvailabilityWindow;
use crate::temporal::{DTime, Weekday};

/// Indica si un recurso está disponible en la franja indicada.
///
/// La ausencia de ventanas (`None`) representa disponibilidad total.
/// Esta noción es independiente de la compatibilidad con una actividad.
pub fn resource_available(
    availability: Option<&[AvailabilityWindow]>,
    weekday: Weekday,
    start: DTime,
    end: DTime,
) -> bool {
    match availability {
        None => true,
        Some(windows) => windows
            .iter()
            .any(|window| window.contains(weekday, start, end)),
    }
}
