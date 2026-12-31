use serde_json::{Map, Value, json};
use serde::{Deserialize, Serialize};

use super::error::WorkspaceError;
use super::model::Workspace;

/// Versión del documento persistido.
///
/// v0: `Workspace` serializado sin envelope ni `provenance`.
/// v1: envelope con `schemaVersion`, `revision` y `workspace` (con `provenance`).
/// v2: modelo ULSA de oferta: demanda por materia+turno, grupos de oferta y
///     reglas de sesión fijas (sin estructura académica ni política configurable).
/// v3: plano espacial en cuadrícula de celdas (sin canvas geométrico).
pub const CURRENT_SCHEMA_VERSION: u32 = 3;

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
    if let Some(workspace) = workspace_value.as_object_mut() {
        workspace.remove("spatial_layout");
        workspace.remove("spatialLayout");
    }
    serde_json::from_value(workspace_value)
        .map_err(|error| WorkspaceError::Storage(format!("migración inválida: {error}")))
}

/// Migración v0/v1 → v2: preserva catálogo y recursos, convierte secciones en
/// grupos de oferta y descarta la estructura académica (planes, cohortes y
/// grupos de estudiantes). Deriva demandas a partir de los grupos resultantes.
fn migrate_legacy_workspace(mut workspace: Value) -> Result<Value, WorkspaceError> {
    let Some(institution) = workspace.get_mut("institution").and_then(Value::as_object_mut) else {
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
        let id = obj.get("id").and_then(Value::as_str).unwrap_or("").to_string();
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

    if let Some(subjects) = institution.get_mut("subjects").and_then(Value::as_array_mut) {
        for subject in subjects {
            if let Some(subject) = subject.as_object_mut() {
                subject
                    .entry("weekly_periods")
                    .or_insert(json!(4));
                subject
                    .entry("required_tags")
                    .or_insert(json!([]));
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

    if let Some(provenance) = workspace.get_mut("provenance").and_then(Value::as_object_mut) {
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
