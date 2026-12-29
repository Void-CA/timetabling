use timetabling::institution::{
    TeacherGroupPreference, TeacherLoadStatus, Validator, evaluate_plan,
};
use timetabling::temporal::Weekday;

use super::support::{at, full_institution, full_plan};

#[test]
fn flujo_completo_institucional_valido() {
    let institution = full_institution();
    let plan = full_plan();
    let validation = Validator::validate_plan(&institution, &plan);
    let report = evaluate_plan(&institution, &plan);

    assert!(validation.is_valid(), "{validation:?}");
    assert!(report.is_valid());

    assert_eq!(report.coverage.len(), 4);
    assert!(
        report
            .coverage
            .iter()
            .all(|section| section.completion_ratio == 1.0)
    );
    assert_eq!(report.demand.required_sessions, 7);
    assert_eq!(report.demand.scheduled_sessions, 7);
    assert_eq!(report.demand.unplaced_sessions, 0);
    assert_eq!(report.demand.required_periods, 17);
    assert_eq!(report.demand.scheduled_periods, 17);
    assert_eq!(report.demand.unplaced_periods, 0);
    assert_eq!(report.demand.completion_ratio, 1.0);

    let mate_load = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t-mate")
        .unwrap();
    assert_eq!(mate_load.periods, 7);
    assert_eq!(mate_load.status, TeacherLoadStatus::WithinRecommended);

    let unused_load = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t-comp")
        .unwrap();
    assert_eq!(unused_load.periods, 0);
    assert_eq!(unused_load.status, TeacherLoadStatus::WithinRecommended);

    assert_eq!(
        report.teacher_group_preferences,
        vec![TeacherGroupPreference {
            teacher_id: "t-mate".into(),
            student_group_id: "igi-1-a".into(),
            subject_ids: vec!["mate-1".into(), "prog-1".into()],
        }]
    );

    // 4 días × 8 bloques - 2 bloques reservados el miércoles = 30 slots.
    assert_eq!(report.slot_usage.len(), 30);
    assert_eq!(
        report
            .slot_usage
            .iter()
            .filter(|slot| slot.weekday == Weekday::Wednesday)
            .count(),
        6
    );
    assert_eq!(
        report
            .slot_usage
            .iter()
            .filter(|slot| { slot.weekday == Weekday::Wednesday && slot.start >= at(15, 0) })
            .count(),
        0
    );
    assert_eq!(
        report
            .slot_usage
            .iter()
            .map(|slot| slot.sessions)
            .sum::<u32>(),
        17
    );

    let monday_13 = report
        .slot_usage
        .iter()
        .find(|slot| slot.weekday == Weekday::Monday && slot.start == at(13, 0))
        .unwrap();
    assert_eq!(monday_13.sessions, 1);

    let aula = report
        .space_utilization
        .iter()
        .find(|space| space.space_id == "a101")
        .unwrap();
    assert_eq!(aula.used_periods, 10);
    assert_eq!(aula.available_periods, 30);
    assert!((aula.ratio - 10.0 / 30.0).abs() < 1e-6);

    let lab = report
        .space_utilization
        .iter()
        .find(|space| space.space_id == "lab")
        .unwrap();
    assert_eq!(lab.used_periods, 3);
    assert_eq!(lab.available_periods, 30);

    let support = report
        .teacher_utilization
        .iter()
        .find(|teacher| teacher.teacher_id == "t-comp")
        .unwrap();
    assert_eq!(support.used_periods, 0);
    assert_eq!(support.available_periods, 4);

    assert_eq!(report.demand.required_periods, 17);
    assert_eq!(report.demand.scheduled_periods, 17);
    assert_eq!(report.availability_bounds.space_period_bound, 90);
    assert_eq!(report.availability_bounds.teacher_period_bound, 94);
    assert_eq!(report.availability_bounds.peak_space_bound, 3);
    assert_eq!(report.availability_bounds.peak_teacher_bound, 4);
}
