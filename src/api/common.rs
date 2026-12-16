use crate::temporal::day::BlockKind;
use crate::temporal::template::{LunchPolicy, PauseRule, PauseStartWindow, TemplateError};
use crate::temporal::time::{DTime, DTimeSpan};
use crate::temporal::week::Weekday;

use super::error::ApiError;

pub(super) const MAX_MINUTES: u32 = 24 * 60;

pub(super) fn parse_weekday(value: &str) -> Result<Weekday, ApiError> {
    match value.to_ascii_lowercase().as_str() {
        "monday" | "mon" => Ok(Weekday::Monday),
        "tuesday" | "tue" => Ok(Weekday::Tuesday),
        "wednesday" | "wed" => Ok(Weekday::Wednesday),
        "thursday" | "thu" => Ok(Weekday::Thursday),
        "friday" | "fri" => Ok(Weekday::Friday),
        "saturday" | "sat" => Ok(Weekday::Saturday),
        "sunday" | "sun" => Ok(Weekday::Sunday),
        _ => Err(ApiError::validation(
            "invalid_weekday",
            format!("día inválido: {value}"),
            "weekday",
        )),
    }
}

pub(super) fn parse_time(value: &str, field: &'static str) -> Result<DTime, ApiError> {
    let (hour, minutes) = value.split_once(':').ok_or_else(|| {
        ApiError::validation("invalid_time", "la hora debe tener formato HH:MM", field)
    })?;

    let hour = hour.parse::<u8>().map_err(|_| {
        ApiError::validation("invalid_time", format!("hora inválida: {value}"), field)
    })?;
    let minutes = minutes.parse::<u8>().map_err(|_| {
        ApiError::validation("invalid_time", format!("hora inválida: {value}"), field)
    })?;

    DTime::new(hour, minutes, 0)
        .map_err(|_| ApiError::validation("invalid_time", format!("hora inválida: {value}"), field))
}

pub(super) fn parse_lunch_policy(value: Option<&str>) -> Result<LunchPolicy, ApiError> {
    match value.unwrap_or("always") {
        "always" => Ok(LunchPolicy::Always),
        "requiredFrom6Hours" | "atLeast6Hours" => {
            Ok(LunchPolicy::RequiredIfAtLeast(DTimeSpan::from_hours(6)))
        }
        "optional" => Ok(LunchPolicy::Optional),
        _ => Err(ApiError::validation(
            "invalid_lunch_policy",
            "la política de almuerzo debe ser always, requiredFrom6Hours u optional",
            "lunchPolicy",
        )),
    }
}

pub(super) fn parse_pause_parts(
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

pub(super) fn map_template_error(error: TemplateError) -> ApiError {
    let (code, field) = match error {
        TemplateError::ZeroPeriod => ("zero_period", "periodMinutes"),
        TemplateError::ZeroGroupSize => ("zero_group_size", "groupSize"),
        TemplateError::ZeroPause => ("zero_pause", "pauses"),
        TemplateError::InvalidPauseKind => ("invalid_pause_kind", "pauses"),
        TemplateError::InvalidPauseWindow { .. } => ("invalid_pause_window", "pauses"),
        TemplateError::PeriodExceedsDay { .. } => ("period_exceeds_day", "periodMinutes"),
        TemplateError::PauseDoesNotFit { .. } => ("pause_does_not_fit", "pauses"),
        TemplateError::PauseWindowMissed { .. } => ("pause_window_missed", "pauses"),
        TemplateError::MissingLunch => ("missing_lunch", "lunchPolicy"),
        TemplateError::MultipleLunchPauses => ("multiple_lunch_pauses", "pauses"),
    };

    ApiError::validation(code, error.to_string(), field)
}

pub(super) fn block_kind_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Academic => "academic",
        BlockKind::Break => "break",
        BlockKind::EatingBreak => "eatingBreak",
        BlockKind::Unavailable => "unavailable",
    }
}

pub(super) fn lunch_policy_name(policy: LunchPolicy) -> &'static str {
    match policy {
        LunchPolicy::Always => "always",
        LunchPolicy::RequiredIfAtLeast(_) => "requiredFrom6Hours",
        LunchPolicy::Optional => "optional",
    }
}
