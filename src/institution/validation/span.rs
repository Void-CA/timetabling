use crate::institution::model::Section;
use crate::institution::plan::SessionAssignment;
use crate::temporal::{BlockKind, DTime, DaySchedule, WeekCalendar, Weekday};

use super::violation::Violation;

#[derive(Debug, Clone, Copy)]
pub(super) struct Span {
    pub(super) start: DTime,
    pub(super) end: DTime,
}

#[derive(Debug)]
pub(super) enum SpanError {
    DayNotConfigured,
    InvalidStart,
    UnalignedStart,
    ForbiddenPause {
        kind: BlockKind,
        start: DTime,
        end: DTime,
    },
    NotEnoughDayLeft,
}

pub(super) fn resolve_span(
    calendar: &WeekCalendar,
    weekday: Weekday,
    start: DTime,
    periods: u32,
) -> Result<Span, SpanError> {
    let Some(day) = calendar.day(weekday) else {
        return Err(SpanError::DayNotConfigured);
    };

    resolve_span_in_day(day, start, periods)
}

pub(crate) fn resolve_span_bounds(
    calendar: &WeekCalendar,
    weekday: Weekday,
    start: DTime,
    periods: u32,
) -> Option<(DTime, DTime)> {
    resolve_span(calendar, weekday, start, periods)
        .ok()
        .map(|span| (span.start, span.end))
}

fn resolve_span_in_day(day: &DaySchedule, start: DTime, periods: u32) -> Result<Span, SpanError> {
    let blocks = day.blocks();
    let Some(start_index) = blocks
        .iter()
        .position(|block| block.start() == start && block.is_academic())
    else {
        return Err(SpanError::InvalidStart);
    };

    if periods == 2 && start_index > 0 {
        let previous = blocks[start_index - 1].kind();

        if !matches!(previous, BlockKind::Break | BlockKind::EatingBreak) {
            return Err(SpanError::UnalignedStart);
        }
    }

    let mut remaining = periods;

    for block in &blocks[start_index..] {
        if block.is_academic() {
            remaining -= 1;

            if remaining == 0 {
                return Ok(Span {
                    start,
                    end: block.end(),
                });
            }
        } else {
            match block.kind() {
                BlockKind::Break => {}
                kind => {
                    return Err(SpanError::ForbiddenPause {
                        kind,
                        start: block.start(),
                        end: block.end(),
                    });
                }
            }
        }
    }

    Err(SpanError::NotEnoughDayLeft)
}

pub(super) fn push_span_violation(
    section: &Section,
    assignment: &SessionAssignment,
    periods: u32,
    error: SpanError,
    violations: &mut Vec<Violation>,
) {
    match error {
        SpanError::DayNotConfigured => violations.push(Violation::DayNotConfigured {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
        }),
        SpanError::InvalidStart => violations.push(Violation::InvalidStart {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
        }),
        SpanError::UnalignedStart => violations.push(Violation::UnalignedStart {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
        }),
        SpanError::ForbiddenPause {
            kind,
            start: pause_start,
            end: pause_end,
        } => violations.push(Violation::ForbiddenPause {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
            kind,
            pause_start,
            pause_end,
        }),
        SpanError::NotEnoughDayLeft => violations.push(Violation::NotEnoughDayLeft {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
            periods,
        }),
    }
}
