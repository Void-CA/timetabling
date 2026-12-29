use std::collections::BTreeSet;

use crate::institution::model::StudentGroup;
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::change::{ChangeAction, ProjectedChange};
use super::options::GroupGenerationOptions;
use super::preview::GenerationPreview;
use super::provenance::generated_record;

/// Genera o actualiza los grupos de cada cohorte con matrícula declarada.
///
/// El reparto es balanceado, con IDs estables `{cohorte}-gNN`. No elimina
/// grupos referenciados por secciones: los conserva y emite una advertencia.
pub fn generate_groups(
    workspace: &Workspace,
    options: &GroupGenerationOptions,
) -> Result<(Workspace, GenerationPreview), String> {
    if options.max_group_size == 0 {
        return Err("el tamaño máximo de grupo debe ser mayor que cero".to_string());
    }

    let institution = &workspace.institution;
    let cohorts_with_students: BTreeSet<&str> = institution
        .cohorts
        .iter()
        .filter(|cohort| cohort.students.is_some_and(|students| students > 0))
        .map(|cohort| cohort.id.as_str())
        .collect();

    for cohort_id in options.group_counts.keys() {
        if !cohorts_with_students.contains(cohort_id.as_str()) {
            return Err(format!(
                "la cohorte '{cohort_id}' no tiene matrícula declarada para generar grupos"
            ));
        }
    }

    let mut preview = GenerationPreview::default();
    let mut next_groups = institution.student_groups.clone();
    let mut records: Vec<(ProvenanceKey, ProvenanceRecord)> = Vec::new();
    let mut removed_ids: Vec<String> = Vec::new();

    for cohort in &institution.cohorts {
        let Some(students) = cohort.students.filter(|students| *students > 0) else {
            continue;
        };

        let group_count = options
            .group_counts
            .get(&cohort.id)
            .copied()
            .unwrap_or_else(|| students.div_ceil(options.max_group_size))
            .max(1);

        if group_count > students {
            return Err(format!(
                "la cohorte '{}' no puede tener {} grupos para {} estudiantes",
                cohort.id, group_count, students
            ));
        }

        let base = students / group_count;
        let remainder = students % group_count;
        let prefix = format!("{}-g", cohort.id);
        let managed_ids: BTreeSet<String> = institution
            .student_groups
            .iter()
            .filter(|group| group.cohort_id == cohort.id)
            .filter(|group| {
                group
                    .id
                    .strip_prefix(&prefix)
                    .is_some_and(|suffix| suffix.parse::<u32>().is_ok())
            })
            .map(|group| group.id.clone())
            .collect();
        let desired_ids: BTreeSet<String> = (0..group_count)
            .map(|index| format!("{prefix}{:02}", index + 1))
            .collect();
        let referenced_extras: Vec<String> = managed_ids
            .difference(&desired_ids)
            .filter(|group_id| {
                institution
                    .sections
                    .iter()
                    .any(|section| section.student_group_ids.iter().any(|id| id == *group_id))
            })
            .cloned()
            .collect();

        if !referenced_extras.is_empty() {
            for group_id in referenced_extras {
                preview.warnings.push(format!(
                    "No se regeneran los grupos de la cohorte '{}' porque el grupo '{group_id}' está referenciado por secciones.",
                    cohort.id
                ));
            }
            continue;
        }

        for index in 0..group_count {
            let size = base + u32::from(index < remainder);
            let id = format!("{prefix}{:02}", index + 1);
            let desired = StudentGroup::new(id.clone(), &cohort.id, size)
                .expect("los grupos generados tienen id no vacío y tamaño positivo");

            if let Some(existing) = next_groups.iter_mut().find(|group| group.id == id) {
                if *existing != desired {
                    preview.changes.push(ProjectedChange {
                        action: ChangeAction::Update,
                        entity: "student_group",
                        id: id.clone(),
                        detail: format!(
                            "tamaño {} → {} estudiantes ({} matriculados, reparto balanceado)",
                            existing.size, size, students
                        ),
                    });
                    *existing = desired;
                    records.push((
                        ProvenanceKey::entity("student_group", &id),
                        generated_record(
                            "generación automática de grupos",
                            format!(
                                "Derivado de la matrícula {} de la cohorte '{}'.",
                                students, cohort.id
                            ),
                        ),
                    ));
                }
            } else {
                preview.changes.push(ProjectedChange {
                    action: ChangeAction::Create,
                    entity: "student_group",
                    id: id.clone(),
                    detail: format!("{} estudiantes (cohorte '{}')", size, cohort.id),
                });
                next_groups.push(desired);
                records.push((
                    ProvenanceKey::entity("student_group", &id),
                    generated_record(
                        "generación automática de grupos",
                        format!(
                            "Derivado de la matrícula {} de la cohorte '{}'.",
                            students, cohort.id
                        ),
                    ),
                ));
            }
        }

        for managed_id in managed_ids {
            if desired_ids.contains(&managed_id) {
                continue;
            }

            preview.changes.push(ProjectedChange {
                action: ChangeAction::Remove,
                entity: "student_group",
                id: managed_id.clone(),
                detail: "sobra respecto de la matrícula y el tamaño máximo".to_string(),
            });
            removed_ids.push(managed_id);
        }
    }

    if preview.changes.is_empty() && preview.warnings.is_empty() {
        preview
            .warnings
            .push("No hay cambios: los grupos ya coinciden con la matrícula declarada o no hay cohortes con estudiantes.".to_string());
    }

    next_groups.retain(|group| !removed_ids.contains(&group.id));

    let mut next = workspace.clone();
    next.institution.student_groups = next_groups;

    for (key, record) in records {
        next.provenance.insert(key, record);
    }
    for id in removed_ids {
        next.provenance
            .remove(&ProvenanceKey::entity("student_group", &id));
    }

    Ok((next, preview))
}
