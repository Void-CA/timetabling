use std::fmt;

use crate::institution::model::Institution;
use crate::institution::plan::WeeklyPlan;
use crate::institution::validation::resolve_session_span_bounds;
use crate::temporal::{DTime, Weekday};

use super::table::render_table;
use super::weekday_label;

/// Vista en tabla del plan semanal para terminal.
pub struct WeeklyTableView<'a> {
    institution: &'a Institution,
    plan: &'a WeeklyPlan,
}

impl<'a> WeeklyTableView<'a> {
    pub fn new(institution: &'a Institution, plan: &'a WeeklyPlan) -> Self {
        Self { institution, plan }
    }
}

struct ScheduleRow {
    weekday: Weekday,
    start: DTime,
    group_id: String,
    session_index: usize,
    cells: Vec<String>,
}

impl fmt::Display for WeeklyTableView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut rows: Vec<ScheduleRow> = Vec::new();

        for assignment in self.plan.assignments() {
            let group = self.institution.group(&assignment.group_id);

            let subject = group
                .and_then(|group| self.institution.subject(&group.subject_id))
                .map(|subject| subject.name.clone())
                .or_else(|| group.map(|group| group.subject_id.clone()))
                .unwrap_or_else(|| assignment.group_id.clone());

            let group_label = group
                .map(|group| group.id.clone())
                .unwrap_or_else(|| assignment.group_id.clone());

            let teacher = self
                .institution
                .teacher(&assignment.teacher_id)
                .map(|teacher| teacher.name.clone())
                .unwrap_or_else(|| assignment.teacher_id.clone());

            let space = self
                .institution
                .space(&assignment.space_id)
                .map(|space| space.name.clone())
                .unwrap_or_else(|| assignment.space_id.clone());

            let policy = self.institution.session_policy();
            let time_label = group
                .and_then(|group| group.session_layout_with(&policy))
                .and_then(|layout| layout.get(assignment.session_index).copied())
                .and_then(|periods| {
                    resolve_session_span_bounds(
                        &self.institution.calendar,
                        &policy,
                        assignment.weekday,
                        assignment.start,
                        periods,
                    )
                })
                .map(|(start, end)| format!("{start}–{end}"))
                .unwrap_or_else(|| assignment.start.to_string());

            rows.push(ScheduleRow {
                weekday: assignment.weekday,
                start: assignment.start,
                group_id: group_label.clone(),
                session_index: assignment.session_index,
                cells: vec![
                    weekday_label(assignment.weekday).to_string(),
                    time_label,
                    subject,
                    group_label,
                    teacher,
                    space,
                ],
            });
        }

        rows.sort_by(|left, right| {
            left.weekday
                .cmp(&right.weekday)
                .then_with(|| left.start.cmp(&right.start))
                .then_with(|| left.group_id.cmp(&right.group_id))
                .then_with(|| left.session_index.cmp(&right.session_index))
        });

        let mut lines = vec!["Horario semanal".to_string(), String::new()];

        if rows.is_empty() {
            lines.push("Sin sesiones asignadas.".to_string());
        } else {
            let cells: Vec<Vec<String>> = rows.into_iter().map(|row| row.cells).collect();
            lines.push(render_table(
                &["Día", "Horario", "Materia", "Grupo", "Docente", "Espacio"],
                &cells,
            ));
        }

        write!(f, "{}", lines.join("\n"))
    }
}
