use timetabling::institution::{OverlapKind, UnplacedSession, Validator, Violation, evaluate_plan};
use timetabling::temporal::Weekday;

use super::support::{conflict_institution, conflict_plan, has_violation};

#[test]
fn flujo_con_conflictos_y_deficit() {
    let institution = conflict_institution();
    let plan = conflict_plan();

    let validation = Validator::validate_plan(&institution, &plan);
    let report = evaluate_plan(&institution, &plan);

    assert!(!validation.is_valid());
    assert!(!report.is_valid());
    assert_eq!(
        validation.unplaced,
        vec![UnplacedSession {
            section_id: "sin-ubicar-1".into(),
            session_index: 0,
            periods: 3,
        }]
    );

    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::SameDaySessions { section_id, weekday: Weekday::Monday }
            if section_id == "mates-1"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::Teacher(teacher),
            ..
        } if teacher == "t2"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::Overlap {
            kind: OverlapKind::StudentGroup(group),
            ..
        } if group == "g1-a"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::SpaceTooSmall {
            section_id,
            space_id,
            enrollment: 32,
            capacity: 10,
            ..
        } if section_id == "prog-1" && space_id == "small"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::MissingRequiredTag { section_id, tag, .. }
            if section_id == "prog-1" && tag == "lab"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::TeacherNotQualified {
            teacher_id,
            subject_id,
            area_id,
        } if teacher_id == "t2" && subject_id == "prog" && area_id == "comp"
    )));
    assert!(has_violation(&validation, |violation| matches!(
        violation,
        Violation::ReservedWindowOverlap {
            section_id,
            weekday: Weekday::Monday,
            purpose,
            ..
        } if section_id == "reservada-1" && purpose == "actividades institucionales"
    )));

    let reservada = report
        .coverage
        .iter()
        .find(|section| section.section_id == "reservada-1")
        .unwrap();
    assert_eq!(reservada.scheduled_sessions, 0);
    assert_eq!(reservada.unplaced_sessions, 0);
    assert_eq!(reservada.completion_ratio, 0.0);

    let sin_ubicar = report
        .coverage
        .iter()
        .find(|section| section.section_id == "sin-ubicar-1")
        .unwrap();
    assert_eq!(sin_ubicar.scheduled_sessions, 0);
    assert_eq!(sin_ubicar.unplaced_sessions, 1);
    assert_eq!(sin_ubicar.unplaced_periods, 3);

    assert_eq!(report.demand.required_sessions, 5);
    assert_eq!(report.demand.scheduled_sessions, 3);
    assert_eq!(report.demand.unplaced_sessions, 1);
    assert_eq!(report.demand.required_periods, 12);
    assert_eq!(report.demand.scheduled_periods, 7);
    assert_eq!(report.demand.unplaced_periods, 3);
    assert!((report.demand.completion_ratio - 3.0 / 5.0).abs() < 1e-6);
}
