use crate::api::common::{
    block_kind_name, lunch_policy_name, map_template_error, parse_lunch_policy, parse_pause_parts,
    parse_time, parse_weekday,
};
use crate::api::error::ApiError;
use crate::temporal::pattern::DayPattern;
use crate::temporal::template::{DayTemplate, PauseRule};
use crate::temporal::time::DTimeSpan;
use crate::temporal::week::{ReservedWindow, WeekCalendar};

use crate::api::workspace::dto::{
    CalendarDto, DayPatternDto, PauseDto, PauseStartWindowDto, ReservedWindowDto,
};

pub(crate) fn calendar_from_dto(dto: CalendarDto) -> Result<WeekCalendar, ApiError> {
    let template = day_template_from_dto(dto.pattern)?;
    let pattern = DayPattern::new(template).map_err(map_template_error)?;
    let mut excluded = Vec::with_capacity(dto.excluded_weekdays.len());

    for weekday_name in dto.excluded_weekdays {
        excluded.push(parse_weekday(&weekday_name)?);
    }

    let mut reserved = Vec::with_capacity(dto.reserved.len());

    for window in dto.reserved {
        reserved.push(ReservedWindow::new(
            parse_weekday(&window.weekday)?,
            parse_time(&window.start, "calendar.reserved.start")?,
            parse_time(&window.end, "calendar.reserved.end")?,
            window.purpose,
        ));
    }

    Ok(WeekCalendar::new(pattern, excluded).with_reserved(reserved))
}

pub(crate) fn day_template_from_dto(dto: DayPatternDto) -> Result<DayTemplate, ApiError> {
    let start = parse_time(&dto.start, "calendar.patterns.start")?;
    let end = parse_time(&dto.end, "calendar.patterns.end")?;
    let period = DTimeSpan::checked_from_minutes(dto.period_minutes).ok_or_else(|| {
        ApiError::validation(
            "invalid_period",
            "la duración del período es inválida",
            "calendar.patterns.periodMinutes",
        )
    })?;
    let pauses = dto
        .pauses
        .iter()
        .map(|pause| {
            let window = pause
                .start_window
                .as_ref()
                .map(|window| (window.earliest.as_str(), window.latest.as_str()));
            parse_pause_parts(&pause.kind, pause.minutes, window)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let lunch_policy = parse_lunch_policy(Some(dto.lunch_policy.as_str()))?;

    DayTemplate::new(start, end, period, dto.group_size, pauses)
        .map(|template| template.with_lunch_policy(lunch_policy))
        .map_err(map_template_error)
}

pub(crate) fn calendar_to_dto(calendar: &WeekCalendar) -> CalendarDto {
    let excluded_weekdays = calendar
        .excluded_weekdays()
        .map(|weekday| weekday.name().to_string())
        .collect();
    let reserved = calendar
        .reserved()
        .iter()
        .map(|window| ReservedWindowDto {
            weekday: window.weekday.name().to_string(),
            start: window.start.to_string(),
            end: window.end.to_string(),
            purpose: window.purpose.clone(),
        })
        .collect();

    CalendarDto {
        pattern: day_template_to_pattern_dto(calendar.pattern().template()),
        excluded_weekdays,
        reserved,
    }
}

pub(crate) fn day_template_to_pattern_dto(template: &DayTemplate) -> DayPatternDto {
    DayPatternDto {
        start: template.start().to_string(),
        end: template.end().to_string(),
        period_minutes: template.period().as_minutes(),
        group_size: template.group_size(),
        lunch_policy: lunch_policy_name(template.lunch_policy()).to_string(),
        pauses: template.pauses().iter().map(pause_to_dto).collect(),
    }
}

pub(crate) fn pause_to_dto(pause: &PauseRule) -> PauseDto {
    PauseDto {
        kind: block_kind_name(pause.kind()).to_string(),
        minutes: pause.duration().as_minutes(),
        start_window: pause.window().map(|window| PauseStartWindowDto {
            earliest: window.earliest().to_string(),
            latest: window.latest().to_string(),
        }),
    }
}
