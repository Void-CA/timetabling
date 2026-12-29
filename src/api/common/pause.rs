use crate::temporal::day::BlockKind;
use crate::temporal::template::{PauseRule, PauseStartWindow};
use crate::temporal::time::DTimeSpan;

use crate::api::error::ApiError;

use super::template_error::map_template_error;
use super::time::parse_time;

const MAX_MINUTES: u32 = 24 * 60;

pub(crate) fn parse_pause_parts(
    kind: &str,
    minutes: u32,
    window: Option<(&str, &str)>,
) -> Result<PauseRule, ApiError> {
    let kind = match kind {
        "break" => BlockKind::Break,
        "eatingBreak" | "eating_break" => BlockKind::EatingBreak,
        _ => {
            return Err(ApiError::validation(
                "invalid_pause_kind",
                "el tipo de pausa debe ser break o eatingBreak",
                "pauses",
            ));
        }
    };

    if minutes > MAX_MINUTES {
        return Err(ApiError::validation(
            "invalid_pause_duration",
            "la duración de la pausa no puede superar las 24 horas",
            "pauses",
        ));
    }

    let duration = DTimeSpan::checked_from_minutes(minutes).ok_or_else(|| {
        ApiError::validation(
            "invalid_pause_duration",
            "la duración de la pausa es inválida",
            "pauses",
        )
    })?;

    let window = match window {
        Some((earliest, latest)) => Some(
            PauseStartWindow::new(
                parse_time(earliest, "pauses")?,
                parse_time(latest, "pauses")?,
            )
            .map_err(map_template_error)?,
        ),
        None => None,
    };

    match window {
        Some(window) => PauseRule::with_start_window(kind, duration, Some(window)),
        None => PauseRule::new(kind, duration),
    }
    .map_err(map_template_error)
}
