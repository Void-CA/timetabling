use crate::api::common::block_kind_name;
use crate::evaluation::DayScheduleReport;
use crate::workspace::Workspace;

use crate::api::workspace::dto::{
    ReservedWindowDto, TemporalBlockDto, TemporalDayViewDto, TemporalReportDto, TemporalResultsDto,
};

pub(crate) fn temporal_results_to_dto(workspace: &Workspace) -> TemporalResultsDto {
    let calendar = &workspace.institution.calendar;
    let schedule = calendar.pattern().schedule();
    let report = DayScheduleReport::from_schedule(schedule);
    let blocks = schedule
        .blocks()
        .iter()
        .map(|block| TemporalBlockDto {
            start: block.start().to_string(),
            end: block.end().to_string(),
            kind: block_kind_name(block.kind()).to_string(),
            minutes: block.duration().as_minutes(),
        })
        .collect();

    let active_days = calendar
        .active_weekdays()
        .map(|weekday| TemporalDayViewDto {
            weekday: weekday.name().to_string(),
            reserved: calendar
                .reserved()
                .iter()
                .filter(|window| window.weekday == weekday)
                .map(|window| ReservedWindowDto {
                    weekday: window.weekday.name().to_string(),
                    start: window.start.to_string(),
                    end: window.end.to_string(),
                    purpose: window.purpose.clone(),
                })
                .collect(),
        })
        .collect();

    TemporalResultsDto {
        blocks,
        report: TemporalReportDto {
            total_span_minutes: report.total_span.as_minutes(),
            temporal_capacity_minutes: report.academic_time.as_minutes(),
            utilization: report.utilization,
            break_minutes: report.break_time.as_minutes(),
            eating_break_minutes: report.eating_break_time.as_minutes(),
            unavailable_minutes: report.unavailable_time.as_minutes(),
            academic_blocks: report.academic_blocks,
            academic_windows: report.academic_windows,
        },
        active_days,
    }
}
