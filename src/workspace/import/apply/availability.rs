use std::collections::BTreeMap;

use crate::institution::model::AvailabilityWindow;
use crate::temporal::{DTime, Weekday};
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::cell;
use super::super::options::ImportIssue;

fn parse_weekday(value: &str) -> Result<Weekday, ImportIssue> {
    let normalized = value
        .trim()
        .to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u");
    match normalized.as_str() {
        "lunes" | "monday" => Ok(Weekday::Monday),
        "martes" | "tuesday" => Ok(Weekday::Tuesday),
        "miercoles" | "wednesday" => Ok(Weekday::Wednesday),
        "jueves" | "thursday" => Ok(Weekday::Thursday),
        "viernes" | "friday" => Ok(Weekday::Friday),
        "sabado" | "saturday" => Ok(Weekday::Saturday),
        "domingo" | "sunday" => Ok(Weekday::Sunday),
        _ => Err(ImportIssue {
            row: None,
            column: Some("windows".to_string()),
            message: format!("día inválido: '{value}'"),
        }),
    }
}

fn parse_time(value: &str) -> Result<DTime, ImportIssue> {
    let mut parts = value.trim().split(':');
    let hour = parts
        .next()
        .and_then(|part| part.parse::<u8>().ok())
        .ok_or_else(|| ImportIssue {
            row: None,
            column: Some("windows".to_string()),
            message: format!("hora inválida: '{value}'"),
        })?;
    let minute = parts
        .next()
        .and_then(|part| part.parse::<u8>().ok())
        .ok_or_else(|| ImportIssue {
            row: None,
            column: Some("windows".to_string()),
            message: format!("hora inválida: '{value}'"),
        })?;
    DTime::new(hour, minute, 0).map_err(|_| ImportIssue {
        row: None,
        column: Some("windows".to_string()),
        message: format!("hora inválida: '{value}'"),
    })
}

fn parse_windows(raw: &str) -> Result<Option<Vec<AvailabilityWindow>>, ImportIssue> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    let mut windows = Vec::new();
    for item in raw.split([';', '|', '\n']) {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let mut parts = item.split_whitespace();
        let weekday_raw = parts.next().ok_or_else(|| ImportIssue {
            row: None,
            column: Some("windows".to_string()),
            message: format!("ventana inválida: '{item}' (formato: Lunes 08:00-12:00)"),
        })?;
        let range = parts.next().ok_or_else(|| ImportIssue {
            row: None,
            column: Some("windows".to_string()),
            message: format!("ventana inválida: '{item}' (formato: Lunes 08:00-12:00)"),
        })?;
        if parts.next().is_some() {
            return Err(ImportIssue {
                row: None,
                column: Some("windows".to_string()),
                message: format!("ventana inválida: '{item}' (formato: Lunes 08:00-12:00)"),
            });
        }
        let (start_raw, end_raw) = range.split_once('-').ok_or_else(|| ImportIssue {
            row: None,
            column: Some("windows".to_string()),
            message: format!("rango horario inválido: '{range}'"),
        })?;
        let weekday = parse_weekday(weekday_raw)?;
        let start = parse_time(start_raw)?;
        let end = parse_time(end_raw)?;
        let window = AvailabilityWindow::new(weekday, start, end).map_err(|error| ImportIssue {
            row: None,
            column: Some("windows".to_string()),
            message: error.to_string(),
        })?;
        windows.push(window);
    }
    Ok(Some(windows))
}

pub(crate) fn apply_availability(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let resource_raw = cell(columns, fields, "resource_type");
    let normalized = resource_raw.trim().to_lowercase();
    let resource = if normalized.starts_with("doc") || normalized.starts_with("teacher") {
        "teacher"
    } else if normalized.starts_with("esp")
        || normalized.starts_with("space")
        || normalized.starts_with("aula")
    {
        "space"
    } else {
        return Err(ImportIssue {
            row: None,
            column: Some("resource_type".to_string()),
            message: format!("tipo de recurso inválido: '{resource_raw}' (usá Docente o Espacio)"),
        });
    };
    let code = cell(columns, fields, "code").trim().to_string();
    let windows = parse_windows(cell(columns, fields, "windows"))?;

    let changed = if resource == "teacher" {
        let Some(teacher) = workspace
            .institution
            .teachers
            .iter_mut()
            .find(|teacher| teacher.id == code)
        else {
            return Err(ImportIssue {
                row: None,
                column: Some("code".to_string()),
                message: format!("docente desconocido: '{code}'"),
            });
        };
        if teacher.availability == windows {
            false
        } else {
            teacher.availability = windows.clone();
            true
        }
    } else {
        let Some(space) = workspace
            .institution
            .spaces
            .iter_mut()
            .find(|space| space.id == code)
        else {
            return Err(ImportIssue {
                row: None,
                column: Some("code".to_string()),
                message: format!("espacio desconocido: '{code}'"),
            });
        };
        if space.availability == windows {
            false
        } else {
            space.availability = windows.clone();
            true
        }
    };

    if !changed {
        return Ok(Vec::new());
    }

    workspace
        .provenance
        .insert(ProvenanceKey::entity(resource, &code), record.clone());
    let detail = match &windows {
        Some(windows) => format!("disponibilidad: {} ventana(s)", windows.len()),
        None => "disponibilidad: sin restricción".to_string(),
    };
    Ok(vec![ProjectedChange {
        action: ChangeAction::Update,
        entity: resource,
        id: code,
        detail,
    }])
}
