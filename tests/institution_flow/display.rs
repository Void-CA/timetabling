use timetabling::institution::{Validator, WeeklyPlan, WeeklyTableView, evaluate_plan};

use super::support::{conflict_institution, conflict_plan, full_institution, full_plan};

#[test]
fn muestra_tabla_semanal_y_reportes_legibles() {
    let institution = full_institution();
    let plan = full_plan();

    let table = WeeklyTableView::new(&institution, &plan).to_string();
    assert!(table.contains("Horario semanal"));
    assert!(table.contains("Lunes"));
    assert!(table.contains("08:00–09:40"));
    assert!(table.contains("Matemática I"));
    assert!(table.contains("Docente de Matemática y Computación"));
    assert!(table.contains("A101"));

    let empty_table = WeeklyTableView::new(&institution, &WeeklyPlan::default()).to_string();
    assert!(empty_table.contains("Sin sesiones asignadas."));

    let validation = Validator::validate_plan(&institution, &plan).to_string();
    assert!(validation.contains("Validación: VÁLIDA"));
    assert!(validation.contains("Sin errores ni violaciones."));

    let report = evaluate_plan(&institution, &plan).to_string();
    assert!(report.contains("Evaluación: VÁLIDA"));
    assert!(report.contains("Demanda: 7/7 sesiones"));
    assert!(report.contains("Carga docente:"));
    assert!(report.contains("Cobertura de demanda:"));
    assert!(report.contains("Utilización de espacios:"));
    assert!(report.contains("Utilización de docentes:"));
    assert!(report.contains("Uso por franja:"));
    assert!(report.contains("Cota de disponibilidad"));
    assert!(report.contains("t-mate"));
    assert!(report.contains("Dentro de lo recomendado"));

    let conflict_institution = conflict_institution();
    let conflict_plan = conflict_plan();
    let conflict_validation =
        Validator::validate_plan(&conflict_institution, &conflict_plan).to_string();
    assert!(conflict_validation.contains("Validación: INVÁLIDA"));
    assert!(conflict_validation.contains("Violaciones"));
    assert!(conflict_validation.contains("Sesiones sin ubicar"));

    let conflict_report = evaluate_plan(&conflict_institution, &conflict_plan).to_string();
    assert!(conflict_report.contains("Evaluación: INVÁLIDA"));
    assert!(conflict_report.contains("Cobertura de demanda:"));
    assert!(conflict_report.contains("Validación:"));
}
