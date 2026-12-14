use axum::Json;

use super::dto::{BlockResponse, GridReportResponse, GridRequest, GridResponse, PauseRequest};
use super::error::ApiError;
use crate::evaluation::GridReport;
use crate::temporal::day::{BlockKind, DaySchedule};
use crate::temporal::template::{
    DayTemplate, LunchPolicy, PauseRule, PauseStartWindow, TemplateError,
};
use crate::temporal::time::{DTime, DTimeSpan};

const MAX_MINUTES: u32 = 24 * 60;
const MAX_PAUSES: usize = 32;
const MAX_GROUP_SIZE: u32 = 64;

pub(super) async fn grid(Json(request): Json<GridRequest>) -> Result<Json<GridResponse>, ApiError> {
    build_response(request).map(Json)
}

fn build_response(request: GridRequest) -> Result<GridResponse, ApiError> {
    let start = parse_time(&request.start, "start")?;
    let end = parse_time(&request.end, "end")?;
    let lunch_policy = parse_lunch_policy(request.lunch_policy.as_deref())?;

    if request.period_minutes > MAX_MINUTES {
        return Err(ApiError::validation(
            "period_too_long",
            "la duración del período no puede superar las 24 horas",
            "periodMinutes",
        ));
    }

    if request.group_size > MAX_GROUP_SIZE {
        return Err(ApiError::validation(
            "invalid_group_size",
            "el tamaño de grupo es demasiado grande",
            "groupSize",
        ));
    }

    if request.pauses.len() > MAX_PAUSES {
        return Err(ApiError::validation(
            "too_many_pauses",
            "la plantilla tiene demasiadas pausas",
            "pauses",
        ));
    }

    let period = DTimeSpan::checked_from_minutes(request.period_minutes).ok_or_else(|| {
        ApiError::validation(
            "period_too_long",
            "la duración del período es inválida",
            "periodMinutes",
        )
    })?;

    let pauses = request
        .pauses
        .into_iter()
        .map(parse_pause)
        .collect::<Result<Vec<_>, _>>()?;

    let template = DayTemplate::new(start, end, period, request.group_size, pauses)
        .map_err(map_template_error)?
        .with_lunch_policy(lunch_policy);

    let day = template.build().map_err(map_template_error)?;

    Ok(GridResponse {
        blocks: blocks_response(&day),
        report: report_response(&day),
    })
}

fn parse_time(value: &str, field: &'static str) -> Result<DTime, ApiError> {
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

fn parse_lunch_policy(value: Option<&str>) -> Result<LunchPolicy, ApiError> {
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

fn parse_pause(pause: PauseRequest) -> Result<PauseRule, ApiError> {
    let kind = match pause.kind.as_str() {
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

    if pause.minutes > MAX_MINUTES {
        return Err(ApiError::validation(
            "invalid_pause_duration",
            "la duración de la pausa no puede superar las 24 horas",
            "pauses",
        ));
    }

    let duration = DTimeSpan::checked_from_minutes(pause.minutes).ok_or_else(|| {
        ApiError::validation(
            "invalid_pause_duration",
            "la duración de la pausa es inválida",
            "pauses",
        )
    })?;

    let window = match pause.start_window {
        Some(window) => Some(
            PauseStartWindow::new(
                parse_time(&window.earliest, "pauses")?,
                parse_time(&window.latest, "pauses")?,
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

fn map_template_error(error: TemplateError) -> ApiError {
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

fn blocks_response(day: &DaySchedule) -> Vec<BlockResponse> {
    day.blocks()
        .iter()
        .map(|block| BlockResponse {
            start: block.start().to_string(),
            end: block.end().to_string(),
            kind: block_kind_name(block.kind()).to_string(),
            minutes: block.duration().as_minutes(),
        })
        .collect()
}

fn report_response(day: &DaySchedule) -> GridReportResponse {
    let report = GridReport::from_schedule(day);

    GridReportResponse {
        total_span_minutes: report.total_span.as_minutes(),
        academic_capacity_minutes: report.academic_capacity.as_minutes(),
        utilization: report.utilization,
        break_minutes: report.break_time.as_minutes(),
        eating_break_minutes: report.eating_break_time.as_minutes(),
        unavailable_minutes: report.unavailable_time.as_minutes(),
        academic_blocks: report.academic_blocks,
        capacity_windows: report.capacity_windows,
    }
}

fn block_kind_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Academic => "academic",
        BlockKind::Break => "break",
        BlockKind::EatingBreak => "eatingBreak",
        BlockKind::Unavailable => "unavailable",
    }
}

#[cfg(test)]
mod tests {
    use super::super::dto::WindowRequest;
    use super::*;
    use axum::http::StatusCode;

    fn pause(kind: &str, minutes: u32) -> PauseRequest {
        PauseRequest {
            kind: kind.to_string(),
            minutes,
            start_window: None,
        }
    }

    fn ulsa_request() -> GridRequest {
        GridRequest {
            start: "08:00".to_string(),
            end: "16:40".to_string(),
            period_minutes: 50,
            group_size: 2,
            lunch_policy: Some("always".to_string()),
            pauses: vec![
                pause("break", 20),
                pause("eatingBreak", 80),
                pause("break", 20),
            ],
        }
    }

    #[test]
    fn responde_con_la_grilla_ulsa() {
        let response = build_response(ulsa_request()).unwrap();

        assert_eq!(response.blocks.len(), 11);
        assert_eq!(response.report.academic_blocks, 8);
        assert_eq!(response.report.capacity_windows, 4);
        assert_eq!(response.report.total_span_minutes, 520);
        assert_eq!(response.report.academic_capacity_minutes, 400);
        assert_eq!(response.report.break_minutes, 40);
        assert_eq!(response.report.eating_break_minutes, 80);
    }

    #[test]
    fn coloca_todas_las_pausas_con_periodos_cortos() {
        let mut request = ulsa_request();
        request.period_minutes = 5;

        let response = build_response(request).unwrap();
        let lunch = response
            .blocks
            .iter()
            .find(|block| block.kind == "eatingBreak")
            .unwrap();
        let pause_count = response
            .blocks
            .iter()
            .filter(|block| block.kind == "break" || block.kind == "eatingBreak")
            .count();

        assert_eq!(pause_count, 3);
        assert_eq!(lunch.start, "11:00");
        assert_eq!(lunch.minutes, 80);
    }

    #[test]
    fn rechaza_periodo_cero() {
        let mut request = ulsa_request();
        request.period_minutes = 0;

        let error = build_response(request).unwrap_err();

        assert_eq!(error.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error.code, "zero_period");
        assert_eq!(error.field, Some("periodMinutes"));
    }

    #[test]
    fn rechaza_tipo_de_pausa_invalido() {
        let mut request = ulsa_request();
        request.pauses[0].kind = "academic".to_string();

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "invalid_pause_kind");
        assert_eq!(error.field, Some("pauses"));
    }

    #[test]
    fn rechaza_falta_de_almuerzo() {
        let mut request = ulsa_request();
        request.pauses.retain(|pause| pause.kind == "break");

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "missing_lunch");
        assert_eq!(error.field, Some("lunchPolicy"));
    }

    #[test]
    fn permite_sin_almuerzo_si_la_politica_es_opcional() {
        let mut request = ulsa_request();
        request.lunch_policy = Some("optional".to_string());
        request.pauses.retain(|pause| pause.kind == "break");

        assert!(build_response(request).is_ok());
    }

    #[test]
    fn rechaza_ventana_invalida() {
        let mut request = ulsa_request();
        request.pauses[1].start_window = Some(WindowRequest {
            earliest: "13:00".to_string(),
            latest: "11:00".to_string(),
        });

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "invalid_pause_window");
        assert_eq!(error.field, Some("pauses"));
    }

    #[test]
    fn rechaza_ventana_de_almuerzo_inalcanzable() {
        let mut request = ulsa_request();
        request.period_minutes = 180;

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "pause_window_missed");
        assert_eq!(error.field, Some("pauses"));
    }

    #[test]
    fn rechaza_periodo_excesivo_sin_overflow() {
        let mut request = ulsa_request();
        request.period_minutes = u32::MAX;

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "period_too_long");
        assert_eq!(error.field, Some("periodMinutes"));
    }

    #[test]
    fn rechaza_pausa_excesiva_sin_overflow() {
        let mut request = ulsa_request();
        request.pauses[0].minutes = u32::MAX;

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "invalid_pause_duration");
        assert_eq!(error.field, Some("pauses"));
    }

    #[test]
    fn rechaza_demasiadas_pausas() {
        let mut request = ulsa_request();
        request.pauses = (0..33).map(|_| pause("break", 20)).collect();

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "too_many_pauses");
        assert_eq!(error.field, Some("pauses"));
    }

    #[test]
    fn rechaza_grupo_excesivo() {
        let mut request = ulsa_request();
        request.group_size = 65;

        let error = build_response(request).unwrap_err();

        assert_eq!(error.code, "invalid_group_size");
        assert_eq!(error.field, Some("groupSize"));
    }
}
