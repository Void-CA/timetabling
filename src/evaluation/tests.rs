use crate::temporal::day::DaySchedule;
use crate::temporal::template::{DayTemplate, break_pause, eating_break_pause};
use crate::temporal::time::{DTime, DTimeSpan};

use super::day_schedule_report::DayScheduleReport;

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
