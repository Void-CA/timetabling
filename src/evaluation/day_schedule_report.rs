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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::temporal::template::{DayTemplate, break_pause, eating_break_pause};
    use crate::temporal::time::DTime;

    fn at(hour: u8, minutes: u8) -> DTime {
        DTime::new(hour, minutes, 0).unwrap()
    }

    fn ulsa() -> DaySchedule {
        DayTemplate::new(
            at(8, 0),
            at(16, 40),
            DTimeSpan::from_minutes(50),
            2,
            vec![break_pause(20), eating_break_pause(80), break_pause(20)],
        )
        .unwrap()
        .build()
        .unwrap()
    }

    #[test]
    fn describe_la_jornada_ulsa() {
        let report = DayScheduleReport::from_schedule(&ulsa());

        assert_eq!(report.total_span, DTimeSpan::from_minutes(520));
        assert_eq!(report.academic_time, DTimeSpan::from_minutes(400));
        assert_eq!(report.break_time, DTimeSpan::from_minutes(40));
        assert_eq!(report.eating_break_time, DTimeSpan::from_minutes(80));
        assert_eq!(report.unavailable_time, DTimeSpan::zero());
        assert_eq!(report.academic_blocks, 8);
        assert_eq!(report.academic_windows, 4);
        assert!((report.utilization - 400.0 / 520.0).abs() < f32::EPSILON);
    }

    #[test]
    fn cuenta_el_remanente_como_unavailable() {
        let day = DayTemplate::new(
            at(8, 0),
            at(17, 0),
            DTimeSpan::from_minutes(50),
            2,
            vec![break_pause(20), eating_break_pause(80), break_pause(20)],
        )
        .unwrap()
        .build()
        .unwrap();
        let report = DayScheduleReport::from_schedule(&day);

        assert_eq!(report.unavailable_time, DTimeSpan::from_minutes(20));
        assert_eq!(report.total_span, DTimeSpan::from_minutes(540));
    }
}
