use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::institution::model::SpaceKind;

use super::error::WorkspaceError;
use super::model::Workspace;

/// Versión del documento persistido.
///
/// v0: `Workspace` serializado sin envelope ni `provenance`.
/// v1: envelope con `schemaVersion`, `revision` y `workspace` (con `provenance`).
/// v2: modelo ULSA de oferta: demanda por materia+turno, grupos de oferta y
///     reglas de sesión fijas (sin estructura académica ni política configurable).
/// v3: plano espacial en cuadrícula de celdas (sin canvas geométrico).
/// v4: tipo de espacio cerrado (`SpaceKind`) en lugar de tags libres.
/// v5: carreras (`Program`) y malla curricular con prerrequisitos
///     (`CurriculumEntry`); los documentos v4 migran con ambas colecciones vacías.
/// v6: estructura fija ULSA (4 años × 3 cuatrimestres + 5º año solo 1º),
///     `offer_term` del período, demanda y grupo con año.
pub const CURRENT_SCHEMA_VERSION: u32 = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceDocument {
    pub schema_version: u32,
    pub revision: u64,
    pub workspace: Workspace,
}

pub fn encode_workspace_document(
    workspace: &Workspace,
    revision: u64,
) -> Result<(u32, String), WorkspaceError> {
    let document = WorkspaceDocument {
        schema_version: CURRENT_SCHEMA_VERSION,
        revision,
        workspace: workspace.clone(),
    };
    let payload = serde_json::to_string(&document)
        .map_err(|error| WorkspaceError::Storage(format!("no se pudo serializar: {error}")))?;
    Ok((CURRENT_SCHEMA_VERSION, payload))
}

pub fn decode_workspace_document(
    schema_version: u32,
    payload: &str,
) -> Result<Workspace, WorkspaceError> {
    if schema_version > CURRENT_SCHEMA_VERSION {
        return Err(WorkspaceError::Storage(format!(
            "schema_version {} no soportado (actual {})",
            schema_version, CURRENT_SCHEMA_VERSION
        )));
    }

    if schema_version >= CURRENT_SCHEMA_VERSION {
        let document: WorkspaceDocument = serde_json::from_str(payload)
            .map_err(|error| WorkspaceError::Storage(format!("payload inválido: {error}")))?;
        return Ok(document.workspace);
    }

    // v0 es el workspace directo; v1+ trae envelope.
    let raw: Value = serde_json::from_str(payload)
        .map_err(|error| WorkspaceError::Storage(format!("payload legacy inválido: {error}")))?;
    let mut workspace_value = if schema_version == 0 {
        raw
    } else {
        raw.get("workspace").cloned().ok_or_else(|| {
            WorkspaceError::Storage("el documento legacy no contiene workspace".to_string())
        })?
    };
    if schema_version < 2 {
        workspace_value = migrate_legacy_workspace(workspace_value)?;
    }
    // v<3 usaba un canvas en unidades arbitrarias: se descarta el layout
    // anterior y los espacios quedan sin ubicar en la cuadrícula.
    if schema_version < 3
        && let Some(workspace) = workspace_value.as_object_mut()
    {
        workspace.remove("spatial_layout");
        workspace.remove("spatialLayout");
    }
    if schema_version < 4 {
        migrate_space_kinds(&mut workspace_value)?;
    }
    if schema_version < 6 {
        migrate_offer_structure(&mut workspace_value)?;
    }
    serde_json::from_value(workspace_value)
        .map_err(|error| WorkspaceError::Storage(format!("migración inválida: {error}")))
}

/// Migración v0/v1 → v2: preserva catálogo y recursos, convierte secciones en
/// grupos de oferta y descarta la estructura académica (planes, cohortes y
/// grupos de estudiantes). Deriva demandas a partir de los grupos resultantes.
fn migrate_legacy_workspace(mut workspace: Value) -> Result<Value, WorkspaceError> {
    let Some(institution) = workspace
        .get_mut("institution")
        .and_then(Value::as_object_mut)
    else {
        return Err(WorkspaceError::Storage(
            "el workspace legacy no contiene institution".to_string(),
        ));
    };

    let student_sizes: Map<String, Value> = institution
        .get("student_groups")
        .and_then(Value::as_array)
        .map(|groups| {
            groups
                .iter()
                .filter_map(|group| {
                    let id = group.get("id")?.as_str()?.to_string();
                    let size = group.get("size")?.as_u64()?;
                    Some((id, json!(size)))
                })
                .collect()
        })
        .unwrap_or_default();

    let old_sections = institution
        .remove("sections")
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default();
    let mut groups = Vec::new();
    let mut demand_totals: std::collections::BTreeMap<(String, String), u32> =
        std::collections::BTreeMap::new();

    for section in old_sections {
        let Some(obj) = section.as_object() else {
            continue;
        };
        let id = obj
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let subject_id = obj
            .get("subject_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let students: u32 = obj
            .get("student_group_ids")
            .and_then(Value::as_array)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| id.as_str())
                    .filter_map(|id| student_sizes.get(id))
                    .filter_map(Value::as_u64)
                    .sum::<u64>() as u32
            })
            .unwrap_or(0)
            + obj
                .get("irregular_students")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u32;
        let students = students.max(1);
        let shift = "Diurno".to_string();
        *demand_totals
            .entry((subject_id.clone(), shift.clone()))
            .or_default() += students;

        groups.push(json!({
            "id": id,
            "subject_id": subject_id,
            "shift": shift,
            "students": students,
            "weekly_periods": obj.get("weekly_periods").cloned().unwrap_or(json!(4)),
            "teacher_id": obj.get("teacher_id").cloned().unwrap_or(Value::Null),
            "required_tags": obj.get("required_tags").cloned().unwrap_or(json!([])),
            "session_layout_override": obj.get("session_layout_override").cloned().unwrap_or(Value::Null),
            "allow_same_day_sessions": obj.get("allow_same_day_sessions").cloned().unwrap_or(json!(false)),
            "exception_reason": obj.get("exception_reason").cloned().unwrap_or(Value::Null),
        }));
    }

    let demands: Vec<Value> = demand_totals
        .into_iter()
        .map(|((subject_id, shift), students)| {
            json!({
                "subject_id": subject_id,
                "shift": shift,
                "students": students,
            })
        })
        .collect();

    if let Some(subjects) = institution
        .get_mut("subjects")
        .and_then(Value::as_array_mut)
    {
        for subject in subjects {
            if let Some(subject) = subject.as_object_mut() {
                subject.entry("weekly_periods").or_insert(json!(4));
                subject.entry("required_tags").or_insert(json!([]));
            }
        }
    }

    for key in [
        "programs",
        "study_plans",
        "curriculum",
        "cohorts",
        "student_groups",
        "session_policy",
        "load_policy",
    ] {
        institution.remove(key);
    }
    institution.insert("max_group_size".to_string(), json!(30));
    institution.insert("groups".to_string(), Value::Array(groups));
    institution.insert("demands".to_string(), Value::Array(demands));

    if let Some(plan) = workspace.get_mut("plan").and_then(Value::as_object_mut)
        && let Some(assignments) = plan.get_mut("assignments").and_then(Value::as_array_mut)
    {
        for assignment in assignments {
            if let Some(assignment) = assignment.as_object_mut() {
                let group_id = assignment
                    .remove("section_id")
                    .or_else(|| assignment.remove("sectionId"))
                    .or_else(|| assignment.remove("group_id"))
                    .or_else(|| assignment.remove("groupId"))
                    .unwrap_or(json!(""));
                assignment.insert("group_id".to_string(), group_id);
            }
        }
    }

    if let Some(provenance) = workspace
        .get_mut("provenance")
        .and_then(Value::as_object_mut)
    {
        let old = std::mem::take(provenance);
        for (key, value) in old {
            if let Some(rest) = key.strip_prefix("section:") {
                provenance.insert(format!("group:{rest}"), value);
            } else if !key.starts_with("program:")
                && !key.starts_with("study_plan:")
                && !key.starts_with("curriculum:")
                && !key.starts_with("cohort:")
                && !key.starts_with("student_group:")
                && key != "parameter:session_policy"
                && key != "parameter:load_policy"
            {
                provenance.insert(key, value);
            }
        }
    }

    Ok(workspace)
}

/// Migración v<6 → v6: estructura fija ULSA (años/cuatrimestres, año 5 solo 1º),
/// `offer_term` en la institución y `year` en demandas/grupos.
fn migrate_offer_structure(workspace: &mut Value) -> Result<(), WorkspaceError> {
    let Some(institution) = workspace
        .get_mut("institution")
        .and_then(Value::as_object_mut)
    else {
        return Err(WorkspaceError::Storage(
            "el workspace legacy no contiene institution".to_string(),
        ));
    };

    let offer_term = institution
        .get("offer_term")
        .and_then(Value::as_u64)
        .filter(|value| (1..=3).contains(value))
        .unwrap_or(1);
    institution.insert("offer_term".to_string(), json!(offer_term));

    if let Some(programs) = institution
        .get_mut("programs")
        .and_then(Value::as_array_mut)
    {
        for program in programs {
            if let Some(object) = program.as_object_mut() {
                object.remove("term_label");
                object.remove("term_count");
            }
        }
    }

    let mut subject_year: std::collections::BTreeMap<String, u32> =
        std::collections::BTreeMap::new();

    if let Some(curriculum) = institution
        .get_mut("curriculum")
        .and_then(Value::as_array_mut)
    {
        for entry in curriculum {
            let Some(object) = entry.as_object_mut() else {
                continue;
            };
            let (mut year, mut term) = match (
                object.get("year").and_then(Value::as_u64),
                object.get("term").and_then(Value::as_u64),
            ) {
                (Some(year), Some(term)) => (year as u32, term as u32),
                _ => {
                    let level = object
                        .remove("level")
                        .and_then(|value| value.as_u64())
                        .unwrap_or(1)
                        .max(1) as u32;
                    (((level - 1) / 3) + 1, ((level - 1) % 3) + 1)
                }
            };
            if year == 0 || year > 5 {
                year = 5;
                term = 1;
            }
            if year == 5 && term != 1 {
                term = 1;
            }
            if !(1..=3).contains(&term) {
                term = 1;
            }
            object.remove("level");
            object.insert("year".to_string(), json!(year));
            object.insert("term".to_string(), json!(term));
            if let Some(subject_id) = object.get("subject_id").and_then(Value::as_str) {
                subject_year.entry(subject_id.to_string()).or_insert(year);
            }
        }
    }

    if let Some(demands) = institution.get_mut("demands").and_then(Value::as_array_mut) {
        for demand in demands {
            let Some(object) = demand.as_object_mut() else {
                continue;
            };
            let year = object
                .get("year")
                .and_then(Value::as_u64)
                .map(|value| value as u32)
                .filter(|value| (1..=5).contains(value))
                .or_else(|| {
                    object
                        .get("subject_id")
                        .and_then(Value::as_str)
                        .and_then(|subject_id| subject_year.get(subject_id).copied())
                })
                .unwrap_or(1);
            object.insert("year".to_string(), json!(year));
        }
    }

    if let Some(groups) = institution.get_mut("groups").and_then(Value::as_array_mut) {
        for group in groups {
            let Some(object) = group.as_object_mut() else {
                continue;
            };
            let year = object
                .get("year")
                .and_then(Value::as_u64)
                .map(|value| value as u32)
                .filter(|value| (1..=5).contains(value))
                .or_else(|| {
                    object
                        .get("subject_id")
                        .and_then(Value::as_str)
                        .and_then(|subject_id| subject_year.get(subject_id).copied())
                })
                .unwrap_or(1);
            object.insert("year".to_string(), json!(year));
        }
    }

    Ok(())
}

/// Migración v<4 → v4: convierte los tags libres en un único `SpaceKind`.
///
/// Los tags que no representan un tipo de espacio (por ejemplo `proyector`)
/// se descartan. Si no se reconoce ningún tipo se usa `Aula`.
fn migrate_space_kinds(workspace: &mut Value) -> Result<(), WorkspaceError> {
    let Some(institution) = workspace
        .get_mut("institution")
        .and_then(Value::as_object_mut)
    else {
        return Err(WorkspaceError::Storage(
            "el workspace legacy no contiene institution".to_string(),
        ));
    };

    if let Some(spaces) = institution.get_mut("spaces").and_then(Value::as_array_mut) {
        for space in spaces {
            let Some(object) = space.as_object_mut() else {
                continue;
            };
            let kind = match object.remove("tags") {
                Some(tags) => legacy_tags_to_kind(&tags),
                None => object
                    .get("kind")
                    .and_then(Value::as_str)
                    .and_then(|raw| SpaceKind::parse(raw).ok())
                    .unwrap_or_default(),
            };
            object.insert("kind".to_string(), json!(kind.slug()));
        }
    }

    for collection in ["subjects", "groups"] {
        if let Some(items) = institution
            .get_mut(collection)
            .and_then(Value::as_array_mut)
        {
            for item in items {
                let Some(object) = item.as_object_mut() else {
                    continue;
                };
                let kind = match object.remove("required_tags") {
                    Some(tags) => legacy_tags_to_kind(&tags),
                    None => object
                        .get("required_kind")
                        .and_then(Value::as_str)
                        .and_then(|raw| SpaceKind::parse(raw).ok())
                        .unwrap_or_default(),
                };
                object.insert("required_kind".to_string(), json!(kind.slug()));
            }
        }
    }

    Ok(())
}

fn legacy_tags_to_kind(tags: &Value) -> SpaceKind {
    let values: Vec<String> = tags
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();

    if let Some(kind) = values.iter().find_map(|tag| SpaceKind::parse(tag).ok()) {
        return kind;
    }

    let normalized: Vec<String> = values
        .iter()
        .map(|tag| {
            tag.trim()
                .to_lowercase()
                .chars()
                .map(|ch| match ch {
                    'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
                    'é' | 'è' | 'ë' | 'ê' => 'e',
                    'í' | 'ì' | 'ï' | 'î' => 'i',
                    'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
                    'ú' | 'ù' | 'ü' | 'û' => 'u',
                    'ñ' => 'n',
                    other => other,
                })
                .collect::<String>()
        })
        .collect();

    if normalized.iter().any(|tag| tag.contains("dibujo")) {
        SpaceKind::TallerDibujo
    } else if normalized.iter().any(|tag| tag.contains("robotica")) {
        SpaceKind::LaboratorioRobotica
    } else if normalized.iter().any(|tag| tag.contains("electromecan")) {
        SpaceKind::TallerElectromecanica
    } else if normalized.iter().any(|tag| tag.contains("electronica")) {
        SpaceKind::LaboratorioElectronica
    } else if normalized
        .iter()
        .any(|tag| tag.contains("comput") || tag == "lab" || tag.contains("laboratorio"))
    {
        SpaceKind::SalonComputo
    } else if normalized.iter().any(|tag| tag.contains("taller")) {
        SpaceKind::TallerElectromecanica
    } else {
        SpaceKind::Aula
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::seed::blank_workspace;

    #[test]
    fn migra_documento_v4_con_carreras_y_malla_vacias() {
        let workspace = blank_workspace();
        let mut document = serde_json::json!({
            "schemaVersion": 4,
            "revision": 3,
            "workspace": workspace,
        });
        let institution = document["workspace"]["institution"]
            .as_object_mut()
            .unwrap();
        institution.remove("programs");
        institution.remove("curriculum");

        let decoded = decode_workspace_document(4, &document.to_string()).expect("v4 migra a v5");
        assert!(decoded.institution.programs.is_empty());
        assert!(decoded.institution.curriculum.is_empty());
        assert_eq!(
            decoded.institution.subjects.len(),
            workspace.institution.subjects.len()
        );
    }
}
