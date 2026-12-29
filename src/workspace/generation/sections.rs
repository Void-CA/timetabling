use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::change::{ChangeAction, ProjectedChange};
use super::preview::GenerationPreview;
use super::provenance::generated_record;
use super::section_targets::section_targets;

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
