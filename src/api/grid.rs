use axum::Json;

use super::dto::{BlockResponse, GridReportResponse, GridRequest, GridResponse, PauseRequest};
use super::error::ApiError;
use crate::evaluation::GridReport;
use crate::temporal::day::{BlockKind, DaySchedule};
use crate::temporal::template::{DayTemplate, PauseRule, TemplateError};
use crate::temporal::time::{DTime, DTimeSpan};

pub(super) async fn grid(Json(request): Json<GridRequest>) -> Result<Json<GridResponse>, ApiError> {
    build_response(request).map(Json)
}

fn build_response(request: GridRequest) -> Result<GridResponse, ApiError> {
    let start = parse_time(&request.start, "start")?;
    let end = parse_time(&request.end, "end")?;
    let pauses = request
        .pauses
        .into_iter()
        .map(parse_pause)
        .collect::<Result<Vec<_>, _>>()?;

    let template = DayTemplate::new(
        start,
        end,
        DTimeSpan::from_minutes(request.period_minutes),
        request.group_size,
        pauses,
    )
    .map_err(map_template_error)?;

    let day = template.build();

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

    PauseRule::new(kind, DTimeSpan::from_minutes(pause.minutes)).map_err(map_template_error)
}

fn map_template_error(error: TemplateError) -> ApiError {
    let (code, field) = match error {
        TemplateError::ZeroPeriod => ("zero_period", "periodMinutes"),
        TemplateError::ZeroGroupSize => ("zero_group_size", "groupSize"),
        TemplateError::ZeroPause => ("zero_pause", "pauses"),
        TemplateError::InvalidPauseKind => ("invalid_pause_kind", "pauses"),
        TemplateError::PeriodExceedsDay { .. } => ("period_exceeds_day", "periodMinutes"),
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
    use super::*;
    use axum::http::StatusCode;

    fn ulsa_request() -> GridRequest {
        GridRequest {
            start: "08:00".to_string(),
            end: "16:40".to_string(),
            period_minutes: 50,
            group_size: 2,
            pauses: vec![
                PauseRequest {
                    kind: "break".to_string(),
                    minutes: 20,
                },
                PauseRequest {
                    kind: "eatingBreak".to_string(),
                    minutes: 80,
                },
                PauseRequest {
                    kind: "break".to_string(),
                    minutes: 20,
                },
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
}
