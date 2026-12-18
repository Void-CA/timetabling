use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::institution::model::{CurriculumEntry, Institution, Section, StudentGroup};

use super::model::Workspace;
use super::provenance::{
    ConfidenceLevel, DataSource, DataSourceKind, ProvenanceKey, ProvenanceRecord,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeAction {
    Create,
    Update,
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectedChange {
    pub action: ChangeAction,
    pub entity: &'static str,
    pub id: String,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationPreview {
    pub changes: Vec<ProjectedChange>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupGenerationOptions {
    pub max_group_size: u32,
    pub group_counts: BTreeMap<String, u32>,
}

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

/// Genera o actualiza secciones a partir de los planes de estudios y cohortes.
///
/// Por defecto crea una sección por cohorte-materia con todos sus grupos; las
/// entradas con `split_by_group` generan una sección por grupo. Conserva
/// docente, irregulares y excepciones configuradas en secciones existentes.
pub fn generate_sections(workspace: &Workspace) -> Result<(Workspace, GenerationPreview), String> {
    let institution = &workspace.institution;
    let mut preview = GenerationPreview::default();
    let mut next_sections = institution.sections.clone();
    let mut records: Vec<(ProvenanceKey, ProvenanceRecord)> = Vec::new();

    for cohort in &institution.cohorts {
        let (Some(plan_id), Some(level)) = (&cohort.study_plan_id, cohort.level) else {
            continue;
        };

        let Some(plan) = institution.study_plan(plan_id) else {
            preview.warnings.push(format!(
                "La cohorte '{}' referencia un plan desconocido '{plan_id}'.",
                cohort.id
            ));
            continue;
        };

        let groups = institution.groups_for_cohort(&cohort.id);

        if groups.is_empty() {
            preview.warnings.push(format!(
                "La cohorte '{}' no tiene grupos; generá grupos antes de secciones.",
                cohort.id
            ));
            continue;
        }

        let entries = institution.curriculum_entries(plan_id, level);

        if entries.is_empty() {
            preview.warnings.push(format!(
                "El plan '{}' no tiene materias en el nivel {} para la cohorte '{}'.",
                plan.name, level, cohort.id
            ));
            continue;
        }

        for entry in entries {
            let targets = section_targets(cohort.id.as_str(), entry, &groups, institution);

            for desired in targets {
                if let Some(existing) = next_sections
                    .iter_mut()
                    .find(|section| section.id == desired.id)
                {
                    let mut merged = desired.clone();
                    merged.teacher_id = existing.teacher_id.clone();
                    merged.irregular_students = existing.irregular_students;
                    merged.session_layout_override = existing.session_layout_override.clone();
                    merged.allow_same_day_sessions = existing.allow_same_day_sessions;
                    merged.exception_reason = existing.exception_reason.clone();

                    if merged != *existing {
                        preview.changes.push(ProjectedChange {
                            action: ChangeAction::Update,
                            entity: "section",
                            id: desired.id.clone(),
                            detail: format!(
                                "materia/grupos/carga/tags actualizados desde el plan (se conservan docente y excepciones)"
                            ),
                        });
                        *existing = merged;
                        records.push((
                            ProvenanceKey::entity("section", &desired.id),
                            generated_record(
                                "generación automática de secciones",
                                format!(
                                    "Cohorte '{}' · plan '{}' · nivel {}.",
                                    cohort.id, plan.id, level
                                ),
                            ),
                        ));
                    }
                } else {
                    preview.changes.push(ProjectedChange {
                        action: ChangeAction::Create,
                        entity: "section",
                        id: desired.id.clone(),
                        detail: format!(
                            "{} · {} períodos · cohorte '{}'",
                            desired.subject_id, desired.weekly_periods, cohort.id
                        ),
                    });
                    next_sections.push(desired.clone());
                    records.push((
                        ProvenanceKey::entity("section", &desired.id),
                        generated_record(
                            "generación automática de secciones",
                            format!(
                                "Cohorte '{}' · plan '{}' · nivel {}.",
                                cohort.id, plan.id, level
                            ),
                        ),
                    ));
                }
            }
        }
    }

    if preview.changes.is_empty() && preview.warnings.is_empty() {
        preview.warnings.push(
            "No hay cambios: las secciones ya coinciden con los planes o no hay cohortes vinculadas."
                .to_string(),
        );
    }

    let mut next = workspace.clone();
    next.institution.sections = next_sections;

    for (key, record) in records {
        next.provenance.insert(key, record);
    }

    Ok((next, preview))
}

fn section_targets(
    cohort_id: &str,
    entry: &CurriculumEntry,
    groups: &[&StudentGroup],
    institution: &Institution,
) -> Vec<Section> {
    if entry.split_by_group {
        groups
            .iter()
            .enumerate()
            .map(|(index, group)| {
                let id = format!("{cohort_id}-{}-g{:02}", entry.subject_id, index + 1);
                build_section(&id, entry, vec![group.id.clone()], institution)
            })
            .collect()
    } else {
        let id = format!("{cohort_id}-{}", entry.subject_id);
        vec![build_section(
            &id,
            entry,
            groups.iter().map(|group| group.id.clone()).collect(),
            institution,
        )]
    }
}

fn build_section(
    id: &str,
    entry: &CurriculumEntry,
    group_ids: Vec<String>,
    _institution: &Institution,
) -> Section {
    Section::new(
        id,
        entry.subject_id.clone(),
        group_ids,
        0,
        entry.weekly_periods,
        None,
        entry.required_tags.iter().cloned(),
    )
    .expect("las secciones generadas tienen grupos y materia")
}

fn generated_record(reference: &str, note: impl Into<String>) -> ProvenanceRecord {
    ProvenanceRecord {
        source: DataSource {
            kind: DataSourceKind::Inference,
            reference: Some(reference.to_string()),
        },
        confidence: ConfidenceLevel::High,
        note: Some(note.into()),
    }
}
