use crate::temporal::template::TemplateError;

use crate::api::error::ApiError;

pub(crate) fn map_template_error(error: TemplateError) -> ApiError {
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
