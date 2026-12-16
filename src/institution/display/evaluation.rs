use std::fmt;

use crate::institution::evaluation::{EvaluationReport, TeacherLoadStatus};

use super::table::render_table;
use super::weekday_label;

fn percent(ratio: f32) -> String {
    format!("{:.1}%", ratio * 100.0)
}

fn load_status_label(status: &TeacherLoadStatus) -> &'static str {
    match status {
        TeacherLoadStatus::WithinRecommended => "Dentro de lo recomendado",
        TeacherLoadStatus::AboveRecommended => "Sobre lo recomendado",
        TeacherLoadStatus::Alert => "Alerta",
    }
}

impl fmt::Display for EvaluationReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = Vec::new();

        lines.push(format!(
            "Evaluación: {}",
            if self.is_valid() {
                "VÁLIDA"
            } else {
                "INVÁLIDA"
            }
        ));
        lines.push(format!(
            "Demanda: {}/{} sesiones · {}/{} períodos · cobertura {}",
            self.demand.scheduled_sessions,
            self.demand.required_sessions,
            self.demand.scheduled_periods,
            self.demand.required_periods,
            percent(self.demand.completion_ratio)
        ));

        lines.push(String::new());
        lines.push("Carga docente:".to_string());
        let teacher_rows: Vec<Vec<String>> = self
            .teacher_loads
            .iter()
            .map(|load| {
                vec![
                    load.teacher_id.clone(),
                    load.periods.to_string(),
                    load_status_label(&load.status).to_string(),
                ]
            })
            .collect();
        lines.push(render_table(
            &["Docente", "Períodos", "Estado"],
            &teacher_rows,
        ));

        if !self.teacher_group_preferences.is_empty() {
            lines.push(String::new());
            lines.push("Preferencias docente-grupo:".to_string());
            let preference_rows: Vec<Vec<String>> = self
                .teacher_group_preferences
                .iter()
                .map(|preference| {
                    vec![
                        preference.teacher_id.clone(),
                        preference.student_group_id.clone(),
                        preference.subject_ids.join(", "),
                    ]
                })
                .collect();
            lines.push(render_table(
                &["Docente", "Grupo", "Materias"],
                &preference_rows,
            ));
        }

        lines.push(String::new());
        lines.push("Cobertura de demanda:".to_string());
        let coverage_rows: Vec<Vec<String>> = self
            .coverage
            .iter()
            .map(|section| {
                vec![
                    section.section_id.clone(),
                    section.subject_id.clone(),
                    format!(
                        "{}/{}",
                        section.scheduled_sessions, section.required_sessions
                    ),
                    format!("{}/{}", section.scheduled_periods, section.required_periods),
                    percent(section.completion_ratio),
                ]
            })
            .collect();
        lines.push(render_table(
            &["Sección", "Materia", "Sesiones", "Períodos", "Cobertura"],
            &coverage_rows,
        ));

        lines.push(String::new());
        lines.push("Utilización de espacios:".to_string());
        let space_rows: Vec<Vec<String>> = self
            .space_utilization
            .iter()
            .map(|space| {
                vec![
                    space.space_id.clone(),
                    space.used_periods.to_string(),
                    space.available_periods.to_string(),
                    percent(space.ratio),
                ]
            })
            .collect();
        lines.push(render_table(
            &["Espacio", "Usados", "Disponibles", "Uso"],
            &space_rows,
        ));

        lines.push(String::new());
        lines.push("Utilización de docentes:".to_string());
        let teacher_usage_rows: Vec<Vec<String>> = self
            .teacher_utilization
            .iter()
            .map(|teacher| {
                vec![
                    teacher.teacher_id.clone(),
                    teacher.used_periods.to_string(),
                    teacher.available_periods.to_string(),
                    percent(teacher.ratio),
                ]
            })
            .collect();
        lines.push(render_table(
            &["Docente", "Usados", "Disponibles", "Uso"],
            &teacher_usage_rows,
        ));

        lines.push(String::new());
        lines.push("Uso por franja:".to_string());
        let slot_rows: Vec<Vec<String>> = self
            .slot_usage
            .iter()
            .map(|slot| {
                vec![
                    weekday_label(slot.weekday).to_string(),
                    format!("{}–{}", slot.start, slot.end),
                    slot.sessions.to_string(),
                ]
            })
            .collect();
        lines.push(render_table(&["Día", "Horario", "Sesiones"], &slot_rows));

        lines.push(String::new());
        lines.push("Capacidad orientativa:".to_string());
        lines.push(format!(
            "  Períodos requeridos: {} · programados: {}",
            self.capacity.required_periods, self.capacity.scheduled_periods
        ));
        lines.push(format!(
            "  Espacios: {} períodos-disponibles/semana · pico simultáneo: {}",
            self.capacity.space_period_capacity, self.capacity.peak_space_capacity
        ));
        lines.push(format!(
            "  Docentes: {} períodos-disponibles/semana · pico simultáneo: {}",
            self.capacity.teacher_period_capacity, self.capacity.peak_teacher_capacity
        ));

        lines.push(String::new());
        lines.push("Validación:".to_string());
        lines.push(self.validation.to_string());

        write!(f, "{}", lines.join("\n"))
    }
}
