use std::collections::{BTreeMap, BTreeSet};

use crate::institution::model::{Demand, Group};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{DataSourceKind, ProvenanceKey, ProvenanceRecord};

use super::change::{ChangeAction, ProjectedChange};
use super::preview::GenerationPreview;
use super::provenance::generated_record;

pub const GENERATED_GROUP_REFERENCE: &str = "generación automática de oferta";

/// Genera o actualiza la oferta de grupos a partir de la demanda por materia y turno.
///
/// La cantidad de grupos por demanda es `ceil(estudiantes / max_group_size)` con
/// reparto balanceado; los IDs son `{materia}-A{año}-G{n}` secuenciales por
/// materia y año. Conserva docente y excepciones de los grupos existentes con el
/// mismo ID.
/// Los grupos generados que dejan de corresponder se eliminan salvo que estén
/// referenciados por el plan semanal; los grupos manuales nunca se eliminan.
pub fn generate_groups(workspace: &Workspace) -> Result<(Workspace, GenerationPreview), String> {
    let institution = &workspace.institution;
    let max_group_size = institution.max_group_size;

    if max_group_size == 0 {
        return Err("el tamaño máximo de grupo debe ser mayor que cero".to_string());
    }

    let mut demands_by_subject: BTreeMap<&str, Vec<&Demand>> = BTreeMap::new();
    for demand in &institution.demands {
        demands_by_subject
            .entry(demand.subject_id.as_str())
            .or_default()
            .push(demand);
    }

    let mut preview = GenerationPreview::default();
    let mut desired: Vec<(Group, &Demand)> = Vec::new();

    for (subject_id, mut demands) in demands_by_subject {
        demands.sort_by(|left, right| {
            left.year
                .cmp(&right.year)
                .then_with(|| left.shift.cmp(&right.shift))
        });
        let Some(subject) = institution.subject(subject_id) else {
            return Err(format!(
                "la demanda referencia una materia desconocida '{subject_id}'"
            ));
        };

        let mut current_year: Option<u32> = None;
        let mut number = 0u32;
        let mut effective_max = max_group_size;
        let max_compatible_capacity = institution
            .spaces
            .iter()
            .filter(|space| space.kind == subject.required_kind)
            .map(|space| space.capacity)
            .max();

        if let Some(capacity) = max_compatible_capacity
            && capacity > 0
            && capacity < effective_max
        {
            effective_max = capacity;
            preview.warnings.push(format!(
                "Se ajustó el tamaño máximo de grupo de '{}' a {} por la capacidad máxima de aulas compatibles.",
                subject.id, capacity
            ));
        }

        for demand in demands {
            if demand.students == 0 {
                return Err(format!(
                    "la demanda de '{}' en año {} y turno '{}' tiene cero estudiantes",
                    demand.subject_id, demand.year, demand.shift
                ));
            }

            if current_year != Some(demand.year) {
                current_year = Some(demand.year);
                number = 0;
            }

            let group_count = demand.students.div_ceil(effective_max).max(1);
            let base = demand.students / group_count;
            let remainder = demand.students % group_count;

            for index in 0..group_count {
                number += 1;
                let id = format!("{subject_id}-A{}-G{number}", demand.year);
                let size = base + u32::from(index < remainder);
                let mut group = Group::new(
                    &id,
                    subject_id,
                    demand.year,
                    &demand.shift,
                    size,
                    subject.weekly_periods,
                    None,
                    subject.required_kind,
                )
                .expect("los grupos generados tienen id no vacío");

                if let Some(existing) = institution.group(&id) {
                    group.teacher_id = existing.teacher_id.clone();
                    group.session_layout_override = existing.session_layout_override.clone();
                    group.allow_same_day_sessions = existing.allow_same_day_sessions;
                    group.exception_reason = existing.exception_reason.clone();
                }

                desired.push((group, demand));
            }
        }
    }

    let desired_ids: BTreeSet<&str> = desired.iter().map(|(group, _)| group.id.as_str()).collect();
    let referenced_in_plan: BTreeSet<&str> = workspace
        .plan
        .assignments()
        .iter()
        .map(|assignment| assignment.group_id.as_str())
        .collect();

    let mut next_groups = institution.groups.clone();
    let mut records: Vec<(ProvenanceKey, ProvenanceRecord)> = Vec::new();

    for (desired_group, demand) in &desired {
        if let Some(existing) = next_groups
            .iter_mut()
            .find(|group| group.id == desired_group.id)
        {
            let mut merged = desired_group.clone();
            merged.teacher_id = existing.teacher_id.clone();
            merged.session_layout_override = existing.session_layout_override.clone();
            merged.allow_same_day_sessions = existing.allow_same_day_sessions;
            merged.exception_reason = existing.exception_reason.clone();

            if merged != *existing {
                preview.changes.push(ProjectedChange {
                    action: ChangeAction::Update,
                    entity: "group",
                    id: merged.id.clone(),
                    detail: format!(
                        "{} estudiantes · año {} · turno '{}' (demanda de {} estudiantes)",
                        merged.students, merged.year, merged.shift, demand.students
                    ),
                });
                *existing = merged.clone();
                records.push((
                    ProvenanceKey::entity("group", &merged.id),
                    generated_record(
                        GENERATED_GROUP_REFERENCE,
                        format!(
                            "Derivado de la demanda de {} estudiantes de '{}' en año {} y turno '{}'.",
                            demand.students, demand.subject_id, demand.year, demand.shift
                        ),
                    ),
                ));
            }
        } else {
            preview.changes.push(ProjectedChange {
                action: ChangeAction::Create,
                entity: "group",
                id: desired_group.id.clone(),
                detail: format!(
                    "{} estudiantes · año {} · turno '{}' (demanda de {} estudiantes)",
                    desired_group.students,
                    desired_group.year,
                    desired_group.shift,
                    demand.students
                ),
            });
            next_groups.push(desired_group.clone());
            records.push((
                ProvenanceKey::entity("group", &desired_group.id),
                generated_record(
                    GENERATED_GROUP_REFERENCE,
                    format!(
                        "Derivado de la demanda de {} estudiantes de '{}' en año {} y turno '{}'.",
                        demand.students, demand.subject_id, demand.year, demand.shift
                    ),
                ),
            ));
        }
    }

    let mut removed_ids: Vec<String> = Vec::new();

    for existing in &institution.groups {
        if desired_ids.contains(existing.id.as_str()) {
            continue;
        }
        if !is_managed_group(workspace, &existing.id) {
            continue;
        }
        if referenced_in_plan.contains(existing.id.as_str()) {
            preview.warnings.push(format!(
                "No se elimina el grupo '{}' porque está referenciado por el plan semanal.",
                existing.id
            ));
            continue;
        }
        preview.changes.push(ProjectedChange {
            action: ChangeAction::Remove,
            entity: "group",
            id: existing.id.clone(),
            detail: "ya no corresponde a la demanda vigente".to_string(),
        });
        removed_ids.push(existing.id.clone());
    }

    if preview.changes.is_empty() && preview.warnings.is_empty() {
        preview
            .warnings
            .push("No hay cambios: la oferta ya coincide con la demanda vigente.".to_string());
    }

    let mut next = workspace.clone();
    next_groups.retain(|group| !removed_ids.contains(&group.id));
    next.institution.groups = next_groups;

    for (key, record) in records {
        next.provenance.insert(key, record);
    }
    for id in &removed_ids {
        next.provenance.remove(&ProvenanceKey::entity("group", id));
    }

    Ok((next, preview))
}

fn is_managed_group(workspace: &Workspace, group_id: &str) -> bool {
    workspace
        .provenance
        .get(&ProvenanceKey::entity("group", group_id))
        .is_some_and(|record| {
            record.source.kind == DataSourceKind::Inference
                && record.source.reference.as_deref() == Some(GENERATED_GROUP_REFERENCE)
        })
}
