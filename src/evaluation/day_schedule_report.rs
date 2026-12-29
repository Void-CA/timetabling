use crate::temporal::day::{BlockKind, DaySchedule};
use crate::temporal::time::DTimeSpan;

/// Perfil estructural de una jornada.
///
/// Es una vista derivada: no forma parte de `DaySchedule` y no evalúa calidad
/// por sí sola.
#[derive(Debug, Clone, PartialEq)]
pub struct DayScheduleReport {
    pub total_span: DTimeSpan,
    pub academic_time: DTimeSpan,
    pub utilization: f32,
    pub break_time: DTimeSpan,
    pub eating_break_time: DTimeSpan,
    pub unavailable_time: DTimeSpan,
    pub academic_blocks: usize,
    pub academic_windows: usize,
}

impl DayScheduleReport {
    pub fn from_schedule(day: &DaySchedule) -> Self {
        let mut break_time = DTimeSpan::zero();
        let mut eating_break_time = DTimeSpan::zero();
        let mut unavailable_time = DTimeSpan::zero();

        for block in day.blocks() {
            match block.kind() {
                BlockKind::Academic => {}
                BlockKind::Break => break_time = break_time + block.duration(),
                BlockKind::EatingBreak => eating_break_time = eating_break_time + block.duration(),
                BlockKind::Unavailable => unavailable_time = unavailable_time + block.duration(),
            }
        }

        let total_span = day.total_span();
        let academic_time = day.academic_time();
        let utilization = if total_span.is_zero() {
            0.0
        } else {
            academic_time.as_seconds() as f32 / total_span.as_seconds() as f32
        };

        Self {
            total_span,
            academic_time,
            utilization,
            break_time,
            eating_break_time,
            unavailable_time,
            academic_blocks: day.academic_blocks().count(),
            academic_windows: count_academic_windows(day),
        }
    }
}

fn count_academic_windows(day: &DaySchedule) -> usize {
    let mut windows = 0;
    let mut inside_window = false;

    for block in day.blocks() {
        if block.is_academic() {
            if !inside_window {
                windows += 1;
                inside_window = true;
            }
        } else {
            inside_window = false;
        }
    }

    windows
}
