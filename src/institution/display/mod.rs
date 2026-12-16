mod evaluation;
mod schedule;
mod table;
mod validation;

pub use self::schedule::WeeklyTableView;

use crate::temporal::Weekday;

pub(super) fn weekday_label(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Monday => "Lunes",
        Weekday::Tuesday => "Martes",
        Weekday::Wednesday => "Miércoles",
        Weekday::Thursday => "Jueves",
        Weekday::Friday => "Viernes",
        Weekday::Saturday => "Sábado",
        Weekday::Sunday => "Domingo",
    }
}
