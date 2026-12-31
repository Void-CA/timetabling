use std::collections::{BTreeMap, BTreeSet};

use crate::institution::availability::resource_available;
use crate::institution::compatibility::{
    space_fits_enrollment, space_matches_required_kind, teacher_qualified_for_subject,
};
use crate::institution::model::{Group, Institution, Space, Subject, Teacher};
use crate::institution::plan::{SessionAssignment, WeeklyPlan};
use crate::institution::validation::resolve_session_span_bounds;
use crate::temporal::{DTime, Weekday};
use crate::workspace::model::Workspace;

use super::generation::{ChangeAction, GenerationPreview, ProjectedChange};

#[derive(Debug, Clone, Copy)]
struct Slot {
    weekday: Weekday,
    start: DTime,
    end: DTime,
}

#[derive(Debug, Clone)]
struct BusyInterval {
    weekday: Weekday,
    start: DTime,
    end: DTime,
}

fn overlaps(a_start: DTime, a_end: DTime, b_start: DTime, b_end: DTime) -> bool {
    a_start < b_end && b_start < a_end
}

fn weekday_label(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Monday => "Lunes",
        Weekday::Tuesday => "Martes",
        Weekday::Wednesday => "Miércoles",
        Weekday::Thursday => "Jueves",
        Weekday::Friday => "Viernes",
        Weekday::Saturday => "Sábado",
        Weekday::Sunday => "Domingo",
    }
}

fn weekday_index(weekday: Weekday) -> u32 {
    Weekday::ALL
        .iter()
        .position(|candidate| *candidate == weekday)
        .unwrap_or(0) as u32
}

fn is_busy(intervals: &[BusyInterval], weekday: Weekday, start: DTime, end: DTime) -> bool {
    intervals.iter().any(|interval| {
        interval.weekday == weekday && overlaps(interval.start, interval.end, start, end)
    })
}

fn slots_for_periods(
    institution: &Institution,
    periods: u32,
    cache: &mut BTreeMap<u32, Vec<Slot>>,
) -> Vec<Slot> {
    if let Some(slots) = cache.get(&periods) {
        return slots.clone();
    }

    let calendar = &institution.calendar;
    let policy = institution.session_policy();
    let mut slots = Vec::new();

    for weekday in calendar.active_weekdays() {
        let Some(day) = calendar.day(weekday) else {
            continue;
        };

        for block in day.academic_blocks() {
            let start = block.start();
            let Some((resolved_start, end)) = resolve_session_span_bounds(
                calendar, &policy, weekday, start, periods,
            ) else {
                continue;
            };

            if calendar
                .reserved()
                .iter()
                .any(|window| window.overlaps(weekday, resolved_start, end))
            {
                continue;
            }

            slots.push(Slot {
                weekday,
                start: resolved_start,
                end,
            });
        }
    }

    slots.sort_by_key(|slot| (weekday_index(slot.weekday), slot.start.as_seconds()));
    cache.insert(periods, slots.clone());
    slots
}

/// Completa las sesiones pendientes del plan eligiendo docente, aula y horario.
///
/// No reemplaza asignaciones existentes: solo ubica las sesiones sin asignar.
/// Los docentes ya fijados en el grupo o usados por sus sesiones existentes se
/// conservan; si el grupo no tiene docente, se elige uno habilitado respetando
/// el tope de carga. Los espacios deben cumplir capacidad y el tipo requerido.
pub fn assign_pending_sessions(
    workspace: &Workspace,
) -> Result<(Workspace, GenerationPreview), String> {
    let institution = &workspace.institution;
    let policy = institution.session_policy();
    let mut preview = GenerationPreview::default();

    let subjects: BTreeMap<&str, &Subject> = institution
        .subjects
        .iter()
        .map(|subject| (subject.id.as_str(), subject))
        .collect();
    let teachers: BTreeMap<&str, &Teacher> = institution
        .teachers
        .iter()
        .map(|teacher| (teacher.id.as_str(), teacher))
        .collect();

    let mut existing_keys: BTreeSet<(String, usize)> = BTreeSet::new();
    let mut teacher_busy: BTreeMap<String, Vec<BusyInterval>> = BTreeMap::new();
    let mut space_busy: BTreeMap<String, Vec<BusyInterval>> = BTreeMap::new();
    let mut group_busy: BTreeMap<String, Vec<BusyInterval>> = BTreeMap::new();
    let mut group_day_count: BTreeMap<(String, Weekday), u32> = BTreeMap::new();
    let mut teacher_load: BTreeMap<String, u32> = BTreeMap::new();
    let mut group_existing_teacher: BTreeMap<String, String> = BTreeMap::new();
    let mut groups_with_existing: BTreeSet<String> = BTreeSet::new();

    for assignment in workspace.plan.assignments() {
        existing_keys.insert((assignment.group_id.clone(), assignment.session_index));
        groups_with_existing.insert(assignment.group_id.clone());

        let Some(group) = institution.group(&assignment.group_id) else {
            continue;
        };
        let Some(layout) = group.session_layout_with(&policy) else {
            continue;
        };
        let Some(&periods) = layout.get(assignment.session_index) else {
            continue;
        };
        let Some((start, end)) = resolve_session_span_bounds(
            &institution.calendar,
            &policy,
            assignment.weekday,
            assignment.start,
            periods,
        ) else {
            continue;
        };

        let interval = BusyInterval {
            weekday: assignment.weekday,
            start,
            end,
        };
        teacher_busy
            .entry(assignment.teacher_id.clone())
            .or_default()
            .push(interval.clone());
        space_busy
            .entry(assignment.space_id.clone())
            .or_default()
            .push(interval.clone());
        group_busy
            .entry(group.id.clone())
            .or_default()
            .push(interval);
        *group_day_count
            .entry((group.id.clone(), assignment.weekday))
            .or_default() += 1;
        *teacher_load.entry(assignment.teacher_id.clone()).or_default() += periods;
        group_existing_teacher
            .entry(group.id.clone())
            .or_insert_with(|| assignment.teacher_id.clone());
    }

    struct GroupTask<'a> {
        group: &'a Group,
        subject: &'a Subject,
        layout: Vec<u32>,
        missing: Vec<usize>,
        compatible_spaces: Vec<&'a Space>,
        fixed_teacher: Option<String>,
    }

    let mut tasks: Vec<GroupTask> = Vec::new();

    for group in &institution.groups {
        let Some(subject) = subjects.get(group.subject_id.as_str()).copied() else {
            continue;
        };
        let Some(layout) = group.session_layout_with(&policy) else {
            continue;
        };

        let missing: Vec<usize> = (0..layout.len())
            .filter(|session_index| {
                !existing_keys.contains(&(group.id.clone(), *session_index))
            })
            .collect();
        if missing.is_empty() {
            continue;
        }

        let compatible_spaces: Vec<&Space> = institution
            .spaces
            .iter()
            .filter(|space| {
                space_fits_enrollment(space, group.students)
                    && space_matches_required_kind(space, group)
            })
            .collect();

        let fixed_teacher = group
            .teacher_id
            .clone()
            .or_else(|| group_existing_teacher.get(&group.id).cloned());

        tasks.push(GroupTask {
            group,
            subject,
            layout,
            missing,
            compatible_spaces,
            fixed_teacher,
        });
    }

    tasks.sort_by(|left, right| {
        left.compatible_spaces
            .len()
            .cmp(&right.compatible_spaces.len())
            .then_with(|| left.fixed_teacher.is_none().cmp(&right.fixed_teacher.is_none()))
            .then_with(|| right.missing.len().cmp(&left.missing.len()))
            .then_with(|| left.group.id.cmp(&right.group.id))
    });

    let mut slots_cache: BTreeMap<u32, Vec<Slot>> = BTreeMap::new();
    let mut additions: Vec<SessionAssignment> = Vec::new();
    let mut next_groups = institution.groups.clone();
    let mut assigned_teacher_by_group: BTreeMap<String, String> = BTreeMap::new();

    for task in tasks {
        if task.compatible_spaces.is_empty() {
            preview.warnings.push(format!(
                "No hay aulas compatibles para el grupo '{}' (cupo {}, tipo requerido {}).",
                task.group.id, task.group.students, task.group.required_kind
            ));
            continue;
        }

        for session_index in task.missing {
            let periods = task.layout[session_index];
            let slots = slots_for_periods(institution, periods, &mut slots_cache);

            if slots.is_empty() {
                preview.warnings.push(format!(
                    "No hay bloques horarios válidos para {} períodos (grupo '{}').",
                    periods, task.group.id
                ));
                continue;
            }

            let preferred_teacher = assigned_teacher_by_group
                .get(&task.group.id)
                .cloned()
                .or_else(|| task.fixed_teacher.clone());

            let mut teacher_candidates: Vec<&Teacher> = match preferred_teacher {
                Some(teacher_id) => teachers
                    .get(teacher_id.as_str())
                    .copied()
                    .into_iter()
                    .collect(),
                None => institution
                    .teachers
                    .iter()
                    .filter(|teacher| {
                        teacher_qualified_for_subject(teacher, task.subject)
                    })
                    .collect(),
            };
            teacher_candidates.sort_by(|left, right| {
                let left_load = teacher_load.get(&left.id).copied().unwrap_or(0);
                let right_load = teacher_load.get(&right.id).copied().unwrap_or(0);
                left_load
                    .cmp(&right_load)
                    .then_with(|| left.id.cmp(&right.id))
            });

            let mut best: Option<(u32, u32, u32, u32, &Slot, &Teacher, &Space)> = None;

            for slot in &slots {
                if policy.requires_distinct_days(task.group.weekly_periods)
                    && !task.group.allow_same_day_sessions
                    && group_day_count
                        .get(&(task.group.id.clone(), slot.weekday))
                        .copied()
                        .unwrap_or(0)
                        > 0
                {
                    continue;
                }

                if let Some(intervals) = group_busy.get(&task.group.id)
                    && is_busy(intervals, slot.weekday, slot.start, slot.end)
                {
                    continue;
                }

                let same_day_count = group_day_count
                    .get(&(task.group.id.clone(), slot.weekday))
                    .copied()
                    .unwrap_or(0);

                for teacher in &teacher_candidates {
                    let load = teacher_load.get(&teacher.id).copied().unwrap_or(0);
                    if teacher
                        .max_weekly_periods
                        .is_some_and(|limit| load + periods > limit)
                    {
                        continue;
                    }
                    if !resource_available(
                        teacher.availability.as_deref(),
                        slot.weekday,
                        slot.start,
                        slot.end,
                    ) {
                        continue;
                    }
                    if let Some(intervals) = teacher_busy.get(&teacher.id)
                        && is_busy(intervals, slot.weekday, slot.start, slot.end)
                    {
                        continue;
                    }

                    for space in &task.compatible_spaces {
                        if !resource_available(
                            space.availability.as_deref(),
                            slot.weekday,
                            slot.start,
                            slot.end,
                        ) {
                            continue;
                        }
                        if let Some(intervals) = space_busy.get(&space.id)
                            && is_busy(intervals, slot.weekday, slot.start, slot.end)
                        {
                            continue;
                        }

                        let slack = space.capacity.saturating_sub(task.group.students);
                        let cost = (
                            load,
                            same_day_count,
                            slack,
                            weekday_index(slot.weekday) * 10_000 + slot.start.as_seconds() / 60,
                        );

                        let better = match best {
                            None => true,
                            Some((best_load, best_day, best_slack, best_minute, ..)) => {
                                cost < (best_load, best_day, best_slack, best_minute)
                            }
                        };
                        if better {
                            best = Some((
                                cost.0, cost.1, cost.2, cost.3, slot, teacher, space,
                            ));
                        }
                    }
                }
            }

            let Some((_, _, _, _, slot, teacher, space)) = best else {
                preview.warnings.push(format!(
                    "No se pudo ubicar la sesión #{} del grupo '{}' ({} períodos): sin docente/aula/horario compatible disponible.",
                    session_index + 1,
                    task.group.id,
                    periods
                ));
                continue;
            };

            let assignment = SessionAssignment::new(
                &task.group.id,
                session_index,
                slot.weekday,
                slot.start,
                &space.id,
                &teacher.id,
            );

            let interval = BusyInterval {
                weekday: slot.weekday,
                start: slot.start,
                end: slot.end,
            };
            teacher_busy
                .entry(teacher.id.clone())
                .or_default()
                .push(interval.clone());
            space_busy
                .entry(space.id.clone())
                .or_default()
                .push(interval.clone());
            group_busy
                .entry(task.group.id.clone())
                .or_default()
                .push(interval);
            *teacher_load.entry(teacher.id.clone()).or_default() += periods;
            *group_day_count
                .entry((task.group.id.clone(), slot.weekday))
                .or_default() += 1;

            if !assigned_teacher_by_group.contains_key(&task.group.id)
                && !groups_with_existing.contains(&task.group.id)
                && task.group.teacher_id.is_none()
            {
                assigned_teacher_by_group
                    .insert(task.group.id.clone(), teacher.id.clone());
                if let Some(group) = next_groups.iter_mut().find(|group| group.id == task.group.id) {
                    group.teacher_id = Some(teacher.id.clone());
                    preview.changes.push(ProjectedChange {
                        action: ChangeAction::Update,
                        entity: "group",
                        id: group.id.clone(),
                        detail: format!("docente asignado: {}", teacher.name),
                    });
                }
            }

            preview.changes.push(ProjectedChange {
                action: ChangeAction::Create,
                entity: "assignment",
                id: format!("{}#{}", task.group.id, session_index),
                detail: format!(
                    "{} · {} {} · {} · {}",
                    task.subject.name,
                    weekday_label(slot.weekday),
                    slot.start,
                    space.name,
                    teacher.name
                ),
            });
            additions.push(assignment);
        }
    }

    if preview.changes.is_empty() && preview.warnings.is_empty() {
        preview
            .warnings
            .push("No hay sesiones pendientes para asignar.".to_string());
    }

    let mut next = workspace.clone();
    let mut assignments = workspace.plan.assignments().to_vec();
    assignments.extend(additions);
    next.plan = WeeklyPlan::new(assignments);
    next.institution.groups = next_groups;

    Ok((next, preview))
}

#[cfg(test)]
mod tests {
    use crate::institution::validation::Validator;
    use crate::institution::plan::WeeklyPlan;
    use crate::workspace::ulsa_default_workspace;

    use super::assign_pending_sessions;

    #[test]
    fn ubica_todas_las_sesiones_pendientes_del_seed() {
        let mut workspace = ulsa_default_workspace();
        workspace.plan = WeeklyPlan::default();
        let (next, preview) = assign_pending_sessions(&workspace).unwrap();
        let report = Validator::validate_plan(&next.institution, &next.plan);
        assert!(report.is_valid(), "{report:?}");
        assert_eq!(next.plan.assignments().len(), 7);
        assert!(preview.warnings.is_empty(), "{:?}", preview.warnings);
        let prog_teacher = next
            .institution
            .group("prog-1-G1")
            .unwrap()
            .teacher_id
            .as_deref();
        assert!(prog_teacher.is_some());
        assert!(next
            .plan
            .assignments()
            .iter()
            .filter(|assignment| assignment.group_id == "prog-1-G1")
            .all(|assignment| Some(assignment.teacher_id.as_str()) == prog_teacher));
    }

    #[test]
    fn deja_pendientes_las_sesiones_sin_aula_compatible() {
        let mut workspace = ulsa_default_workspace();
        workspace.plan = WeeklyPlan::default();
        let group = workspace
            .institution
            .groups
            .iter_mut()
            .find(|group| group.id == "prog-1-G1")
            .unwrap();
        group.required_kind = crate::institution::model::SpaceKind::LaboratorioRobotica;

        let (next, preview) = assign_pending_sessions(&workspace).unwrap();
        assert!(preview
            .warnings
            .iter()
            .any(|warning| warning.contains("No hay aulas compatibles")));
        assert!(!next.plan.assignments().iter().any(|assignment| assignment.group_id == "prog-1-G1"));
    }

    #[test]
    fn respeta_tope_docente_al_asignar() {
        let mut workspace = ulsa_default_workspace();
        workspace.plan = WeeklyPlan::default();
        workspace
            .institution
            .teachers
            .iter_mut()
            .find(|teacher| teacher.id == "t-ingles")
            .unwrap()
            .max_weekly_periods = Some(1);

        let (next, preview) = assign_pending_sessions(&workspace).unwrap();
        assert!(preview
            .warnings
            .iter()
            .any(|warning| warning.contains("ingles-1-G1")));
        assert!(!next.plan.assignments().iter().any(|assignment| assignment.group_id == "ingles-1-G1"));
    }
}
