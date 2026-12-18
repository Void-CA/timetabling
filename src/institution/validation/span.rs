use crate::institution::model::{Section, SessionPolicy};
use crate::institution::plan::SessionAssignment;
use crate::temporal::{BlockKind, DTime, DaySchedule, WeekCalendar, Weekday};

use super::violation::Violation;

#[derive(Debug, Clone, Copy)]
pub(super) struct SessionSpan {
    pub(super) start: DTime,
    pub(super) end: DTime,
}

#[derive(Debug)]
pub(super) enum SessionSpanError {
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

pub(super) fn resolve_session_span(
    calendar: &WeekCalendar,
    policy: &SessionPolicy,
    weekday: Weekday,
    start: DTime,
    periods: u32,
) -> Result<SessionSpan, SessionSpanError> {
    let Some(day) = calendar.day(weekday) else {
        return Err(SessionSpanError::DayNotConfigured);
    };

    resolve_session_span_in_day(day, policy, start, periods)
}

pub(crate) fn resolve_session_span_bounds(
    calendar: &WeekCalendar,
    policy: &SessionPolicy,
    weekday: Weekday,
    start: DTime,
    periods: u32,
) -> Option<(DTime, DTime)> {
    resolve_session_span(calendar, policy, weekday, start, periods)
        .ok()
        .map(|span| (span.start, span.end))
}

fn resolve_session_span_in_day(
    day: &DaySchedule,
    policy: &SessionPolicy,
    start: DTime,
    periods: u32,
) -> Result<SessionSpan, SessionSpanError> {
    let blocks = day.blocks();
    let Some(start_index) = blocks
        .iter()
        .position(|block| block.start() == start && block.is_academic())
    else {
        return Err(SessionSpanError::InvalidStart);
    };

    if policy.requires_aligned_start(periods) && start_index > 0 {
        let previous = blocks[start_index - 1].kind();

        if !matches!(previous, BlockKind::Break | BlockKind::EatingBreak) {
            return Err(SessionSpanError::UnalignedStart);
        }
    }

    let mut remaining = periods;

    for block in &blocks[start_index..] {
        if block.is_academic() {
            remaining -= 1;

            if remaining == 0 {
                return Ok(SessionSpan {
                    start,
                    end: block.end(),
                });
            }
        } else {
            match block.kind() {
                BlockKind::Break if policy.allow_break_crossing => {}
                BlockKind::EatingBreak if policy.allow_eating_break_crossing => {}
                kind => {
                    return Err(SessionSpanError::ForbiddenPause {
                        kind,
                        start: block.start(),
                        end: block.end(),
                    });
                }
            }
        }
    }

    Err(SessionSpanError::NotEnoughDayLeft)
}

pub(super) fn push_session_span_violation(
    section: &Section,
    assignment: &SessionAssignment,
    periods: u32,
    error: SessionSpanError,
    violations: &mut Vec<Violation>,
) {
    match error {
        SessionSpanError::DayNotConfigured => violations.push(Violation::DayNotConfigured {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
        }),
        SessionSpanError::InvalidStart => violations.push(Violation::InvalidStart {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
        }),
        SessionSpanError::UnalignedStart => violations.push(Violation::UnalignedStart {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
        }),
        SessionSpanError::ForbiddenPause {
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
        SessionSpanError::NotEnoughDayLeft => violations.push(Violation::NotEnoughDayLeft {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
            periods,
        }),
    }
}
