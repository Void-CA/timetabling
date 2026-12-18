use super::*;
use crate::temporal::{ReservedWindow, Weekday};

fn approx(left: f32, right: f32) -> bool {
    (left - right).abs() < 1e-6
}

#[test]
fn evalua_un_plan_completo() {
    let report = evaluate_plan(&base_institution(), &valid_plan());

    assert!(report.is_valid());
    assert_eq!(report.coverage.len(), 2);
    assert_eq!(report.demand.required_sessions, 3);
    assert_eq!(report.demand.scheduled_sessions, 3);
    assert_eq!(report.demand.unplaced_sessions, 0);
    assert_eq!(report.demand.required_periods, 7);
    assert_eq!(report.demand.scheduled_periods, 7);
    assert_eq!(report.demand.unplaced_periods, 0);
    assert!(approx(report.demand.completion_ratio, 1.0));

    let mates = report
        .coverage
        .iter()
        .find(|section| section.section_id == "mates-1")
        .unwrap();
    assert_eq!(mates.required_sessions, 2);
    assert_eq!(mates.scheduled_sessions, 2);
    assert_eq!(mates.unplaced_sessions, 0);
    assert_eq!(mates.required_periods, 4);
    assert_eq!(mates.scheduled_periods, 4);

    let prog = report
        .coverage
        .iter()
        .find(|section| section.section_id == "prog-1")
        .unwrap();
    assert_eq!(prog.required_sessions, 1);
    assert_eq!(prog.scheduled_sessions, 1);
    assert_eq!(prog.required_periods, 3);
    assert_eq!(prog.scheduled_periods, 3);
}

#[test]
fn calcula_carga_docente_y_estado() {
    let report = evaluate_plan(&base_institution(), &valid_plan());

    let t1 = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t1")
        .unwrap();
    let t2 = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t2")
        .unwrap();

    assert_eq!(t1.periods, 3);
    assert_eq!(t1.status, TeacherLoadStatus::WithinRecommended);
    assert_eq!(t2.periods, 4);
    assert_eq!(t2.status, TeacherLoadStatus::WithinRecommended);

    let mut institution = base_institution();
    institution.load_policy = TeacherLoadPolicy {
        recommended_weekly_periods: 3,
        alert_after_weekly_periods: 5,
    };
    let report = evaluate_plan(&institution, &valid_plan());
    let t2 = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t2")
        .unwrap();
    assert_eq!(t2.status, TeacherLoadStatus::AboveRecommended);

    institution.load_policy = TeacherLoadPolicy {
        recommended_weekly_periods: 3,
        alert_after_weekly_periods: 3,
    };
    let report = evaluate_plan(&institution, &valid_plan());
    let t2 = report
        .teacher_loads
        .iter()
        .find(|load| load.teacher_id == "t2")
        .unwrap();
    assert_eq!(t2.status, TeacherLoadStatus::Alert);
}

#[test]
fn reporta_docente_con_dos_materias_al_mismo_grupo() {
    let mut institution = base_institution();
    institution
        .teachers
        .iter_mut()
        .find(|teacher| teacher.id == "t2")
        .unwrap()
        .areas
        .insert("comp".into());

    let plan = WeeklyPlan::new(vec![
        SessionAssignment::new("mates-1", 0, Weekday::Monday, at(8, 0), "a101", "t2"),
        SessionAssignment::new("mates-1", 1, Weekday::Tuesday, at(10, 0), "a101", "t2"),
        SessionAssignment::new("prog-1", 0, Weekday::Monday, at(13, 0), "lab", "t2"),
    ]);
    let report = evaluate_plan(&institution, &plan);

    assert!(report.is_valid(), "{:?}", report.validation);
    assert_eq!(
        report.teacher_group_preferences,
        vec![TeacherGroupPreference {
            teacher_id: "t2".into(),
            student_group_id: "igi-1-a".into(),
            subject_ids: vec!["mate".into(), "prog".into()],
        }]
    );
}

#[test]
fn calcula_cobertura_y_deficit() {
    let plan = WeeklyPlan::new(valid_plan().assignments()[..2].to_vec());
    let report = evaluate_plan(&base_institution(), &plan);

    let prog = report
        .coverage
        .iter()
        .find(|section| section.section_id == "prog-1")
        .unwrap();
    assert_eq!(prog.required_sessions, 1);
    assert_eq!(prog.scheduled_sessions, 0);
    assert_eq!(prog.unplaced_sessions, 1);
    assert_eq!(prog.required_periods, 3);
    assert_eq!(prog.scheduled_periods, 0);
    assert_eq!(prog.unplaced_periods, 3);
    assert!(approx(prog.completion_ratio, 0.0));

    assert_eq!(report.demand.required_sessions, 3);
    assert_eq!(report.demand.scheduled_sessions, 2);
    assert_eq!(report.demand.unplaced_sessions, 1);
    assert_eq!(report.demand.required_periods, 7);
    assert_eq!(report.demand.scheduled_periods, 4);
    assert_eq!(report.demand.unplaced_periods, 3);
    assert!(approx(report.demand.completion_ratio, 2.0 / 3.0));
}

#[test]
fn calcula_utilizacion_y_uso_por_franja() {
    let report = evaluate_plan(&base_institution(), &valid_plan());

    // 6 días configurados × 8 bloques académicos = 48 slots semanales.
    assert_eq!(report.slot_usage.len(), 48);
    assert_eq!(
        report
            .slot_usage
            .iter()
            .map(|slot| slot.sessions)
            .sum::<u32>(),
        7
    );

    let monday_8 = report
        .slot_usage
        .iter()
        .find(|slot| slot.weekday == Weekday::Monday && slot.start == at(8, 0))
        .unwrap();
    assert_eq!(monday_8.sessions, 1);

    let monday_13 = report
        .slot_usage
        .iter()
        .find(|slot| slot.weekday == Weekday::Monday && slot.start == at(13, 0))
        .unwrap();
    assert_eq!(monday_13.sessions, 1);

    let tuesday_10 = report
        .slot_usage
        .iter()
        .find(|slot| slot.weekday == Weekday::Tuesday && slot.start == at(10, 0))
        .unwrap();
    assert_eq!(tuesday_10.sessions, 1);

    let a101 = report
        .space_utilization
        .iter()
        .find(|space| space.space_id == "a101")
        .unwrap();
    assert_eq!(a101.used_periods, 4);
    assert_eq!(a101.available_periods, 48);
    assert!(approx(a101.ratio, 4.0 / 48.0));

    let lab = report
        .space_utilization
        .iter()
        .find(|space| space.space_id == "lab")
        .unwrap();
    assert_eq!(lab.used_periods, 3);
    assert_eq!(lab.available_periods, 48);

    let t1 = report
        .teacher_utilization
        .iter()
        .find(|teacher| teacher.teacher_id == "t1")
        .unwrap();
    assert_eq!(t1.used_periods, 3);
    assert_eq!(t1.available_periods, 48);

    let t2 = report
        .teacher_utilization
        .iter()
        .find(|teacher| teacher.teacher_id == "t2")
        .unwrap();
    assert_eq!(t2.used_periods, 4);
    assert_eq!(t2.available_periods, 48);
}

#[test]
fn calcula_cota_de_disponibilidad_y_excluye_reservas() {
    let report = evaluate_plan(&base_institution(), &valid_plan());
    assert_eq!(report.availability_bounds.space_period_bound, 96);
    assert_eq!(report.availability_bounds.teacher_period_bound, 96);
    assert_eq!(report.availability_bounds.peak_space_bound, 2);
    assert_eq!(report.availability_bounds.peak_teacher_bound, 2);

    let mut institution = base_institution();
    institution.calendar = calendar().with_reserved(vec![ReservedWindow::new(
        Weekday::Saturday,
        at(15, 0),
        at(16, 40),
        "actividades institucionales",
    )]);
    let report = evaluate_plan(&institution, &valid_plan());

    assert!(report.is_valid());
    assert_eq!(report.slot_usage.len(), 46);
    assert_eq!(report.availability_bounds.space_period_bound, 92);
    assert_eq!(report.availability_bounds.teacher_period_bound, 92);
}

#[test]
fn respeta_disponibilidad_en_utilizacion_y_capacidad() {
    let mut institution = base_institution();
    institution
        .teachers
        .iter_mut()
        .find(|teacher| teacher.id == "t1")
        .unwrap()
        .availability = Some(vec![
        AvailabilityWindow::new(Weekday::Monday, at(13, 0), at(16, 40)).unwrap(),
    ]);
    let report = evaluate_plan(&institution, &valid_plan());

    assert!(report.is_valid(), "{:?}", report.validation);
    let t1 = report
        .teacher_utilization
        .iter()
        .find(|teacher| teacher.teacher_id == "t1")
        .unwrap();
    assert_eq!(t1.used_periods, 3);
    assert_eq!(t1.available_periods, 4);
    assert!(approx(t1.ratio, 3.0 / 4.0));
    // t2 sigue disponible en los 48 slots; t1 solo en 4.
    assert_eq!(report.availability_bounds.teacher_period_bound, 52);
}

#[test]
fn evaluacion_con_modelo_invalido_no_produce_metricas() {
    let mut institution = base_institution();
    institution.sections[0].subject_id = "nope".into();

    let report = evaluate_plan(&institution, &valid_plan());

    assert!(!report.is_valid());
    assert!(!report.validation.model_errors.is_empty());
    assert!(report.teacher_loads.is_empty());
    assert!(report.space_utilization.is_empty());
    assert!(report.coverage.is_empty());
    assert_eq!(report.demand, DemandSummary::default());
    assert_eq!(
        report.availability_bounds,
        AvailabilityBoundSummary::default()
    );
}
