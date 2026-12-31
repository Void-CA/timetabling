use std::collections::BTreeMap;
use std::fmt;

use crate::institution::model::SpaceKind;
use crate::workspace::import::{TableRow, import_rows};
use crate::workspace::Workspace;
use crate::workspace::{
    ConfidenceLevel, DataSource, DataSourceKind, ImportIssue, ImportTarget, ProjectedChange,
    ProvenanceKey, ProvenanceRecord,
};

use super::parse::{SourceRow, parse_source};
use super::schema::{
    DatasetField, DatasetSchema, FieldKind, find_schema, normalize_key, slugify, split_list,
};
use super::template::render_template;

pub struct DatasetInput<'a> {
    pub bytes: &'a [u8],
    pub file_name: Option<&'a str>,
    pub source_reference: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetImportOutcome {
    pub dataset: String,
    pub changes: Vec<ProjectedChange>,
    pub warnings: Vec<String>,
    pub errors: Vec<ImportIssue>,
    pub workspace: Workspace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetError {
    Unknown(String),
    Template(String),
}

impl fmt::Display for DatasetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(id) => write!(f, "conjunto de datos desconocido: '{id}'"),
            Self::Template(message) => write!(f, "no se pudo generar la plantilla: {message}"),
        }
    }
}

impl std::error::Error for DatasetError {}

pub fn template_for(dataset_id: &str) -> Result<Vec<u8>, DatasetError> {
    let schema =
        find_schema(dataset_id).ok_or_else(|| DatasetError::Unknown(dataset_id.to_string()))?;
    render_template(schema).map_err(DatasetError::Template)
}

pub fn run_dataset_import(
    workspace: &Workspace,
    dataset_id: &str,
    input: DatasetInput<'_>,
) -> Result<DatasetImportOutcome, DatasetError> {
    let schema =
        find_schema(dataset_id).ok_or_else(|| DatasetError::Unknown(dataset_id.to_string()))?;

    let table = match parse_source(input.bytes, input.file_name) {
        Ok(table) => table,
        Err(issue) => {
            return Ok(outcome_with_errors(schema, workspace, vec![issue], Vec::new()));
        }
    };

    let mut warnings = Vec::new();
    let (mapping, column_warnings, column_errors) = map_columns(schema, &table);
    warnings.extend(column_warnings);
    if !column_errors.is_empty() {
        return Ok(outcome_with_errors(
            schema,
            workspace,
            column_errors,
            warnings,
        ));
    }

    if table.rows.is_empty() {
        warnings.push("El archivo no contiene filas de datos.".to_string());
        return Ok(DatasetImportOutcome {
            dataset: schema.id.to_string(),
            changes: Vec::new(),
            warnings,
            errors: Vec::new(),
            workspace: workspace.clone(),
        });
    }

    let (records, diagnose_errors) = diagnose_rows(schema, &table, &mapping);
    if !diagnose_errors.is_empty() {
        return Ok(outcome_with_errors(
            schema,
            workspace,
            diagnose_errors,
            warnings,
        ));
    }

    let (commands, resolve_errors) = match schema.id {
        "planning" => resolve_planning(workspace, schema, &records),
        "teachers" => resolve_teachers(workspace, schema, &records),
        "spaces" => resolve_spaces(&records),
        "subjects" => resolve_subjects(workspace, schema, &records),
        "curriculum" => resolve_curriculum(workspace, schema, &records),
        "demands" => resolve_demands(&records),
        "enrollments" => resolve_enrollments(&records),
        "availability" => resolve_availability(&records),
        _ => (Vec::new(), Vec::new()),
    };
    if !resolve_errors.is_empty() {
        return Ok(outcome_with_errors(
            schema,
            workspace,
            resolve_errors,
            warnings,
        ));
    }

    apply_commands(workspace, schema, &table.sheet, &input, &commands, warnings)
}

fn outcome_with_errors(
    schema: &DatasetSchema,
    workspace: &Workspace,
    errors: Vec<ImportIssue>,
    warnings: Vec<String>,
) -> DatasetImportOutcome {
    DatasetImportOutcome {
        dataset: schema.id.to_string(),
        changes: Vec::new(),
        warnings,
        errors,
        workspace: workspace.clone(),
    }
}

struct ColumnMapping {
    by_field: BTreeMap<&'static str, usize>,
    width: usize,
}

fn field_matches(field: &DatasetField, header_norm: &str) -> bool {
    normalize_key(field.label) == header_norm
        || normalize_key(field.key) == header_norm
        || field
            .aliases
            .iter()
            .any(|alias| normalize_key(alias) == header_norm)
}

fn map_columns(
    schema: &DatasetSchema,
    table: &super::parse::SourceTable,
) -> (ColumnMapping, Vec<String>, Vec<ImportIssue>) {
    let mut by_field: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut seen_headers: BTreeMap<&'static str, String> = BTreeMap::new();
    let mut warnings = Vec::new();
    let mut errors = Vec::new();

    for (index, raw_header) in table.headers.iter().enumerate() {
        let header = raw_header.trim();
        if header.is_empty() {
            continue;
        }
        let normalized = normalize_key(header);
        let Some(field) = schema
            .fields
            .iter()
            .find(|field| field_matches(field, &normalized))
        else {
            warnings.push(format!(
                "La columna «{header}» no se reconoce y se ignorará."
            ));
            continue;
        };
        if let Some(previous) = seen_headers.get(field.key) {
            errors.push(ImportIssue {
                row: Some(table.header_line),
                column: Some(field.label.to_string()),
                message: format!(
                    "La columna «{header}» corresponde a «{}», que ya está cubierta por «{previous}».",
                    field.label
                ),
            });
            continue;
        }
        seen_headers.insert(field.key, header.to_string());
        by_field.insert(field.key, index);
    }

    for field in schema.fields {
        if field.required && !by_field.contains_key(field.key) {
            errors.push(ImportIssue {
                row: Some(table.header_line),
                column: Some(field.label.to_string()),
                message: format!("Falta la columna obligatoria «{}».", field.label),
            });
        }
    }

    (
        ColumnMapping {
            by_field,
            width: table.headers.len(),
        },
        warnings,
        errors,
    )
}

struct RawRecord {
    line: usize,
    values: BTreeMap<&'static str, String>,
}

fn diagnose_rows(
    schema: &DatasetSchema,
    table: &super::parse::SourceTable,
    mapping: &ColumnMapping,
) -> (Vec<RawRecord>, Vec<ImportIssue>) {
    let mut records = Vec::new();
    let mut errors = Vec::new();
    let mut seen_codes: BTreeMap<String, usize> = BTreeMap::new();

    for row in &table.rows {
        if let Some(extra) = row.cells.get(mapping.width..)
            && extra.iter().any(|cell| !cell.trim().is_empty())
        {
            errors.push(ImportIssue {
                row: Some(row.line),
                column: None,
                message: "La fila tiene más columnas que el encabezado.".to_string(),
            });
            continue;
        }

        let mut values = BTreeMap::new();
        for field in schema.fields {
            let value = mapping
                .by_field
                .get(field.key)
                .and_then(|index| row.cells.get(*index))
                .map(|cell| cell.trim().to_string())
                .unwrap_or_default();
            validate_field(field, &value, row, &mut errors);
            values.insert(field.key, value);
        }

        if schema.id != "planning"
            && let Some(code_field) = schema.fields.iter().find(|field| field.key == "codigo")
        {
            let code = values.get("codigo").cloned().unwrap_or_default();
            if !code.is_empty() {
                if let Some(first_line) = seen_codes.get(&code) {
                    errors.push(ImportIssue {
                        row: Some(row.line),
                        column: Some(code_field.label.to_string()),
                        message: format!(
                            "El código «{code}» está repetido (ya aparece en la fila {first_line})."
                        ),
                    });
                } else {
                    seen_codes.insert(code, row.line);
                }
            }
        }

        records.push(RawRecord {
            line: row.line,
            values,
        });
    }

    (records, errors)
}

fn validate_field(
    field: &DatasetField,
    value: &str,
    row: &SourceRow,
    errors: &mut Vec<ImportIssue>,
) {
    let column = Some(field.label.to_string());

    if value.is_empty() {
        if field.required {
            errors.push(ImportIssue {
                row: Some(row.line),
                column,
                message: format!("Falta completar «{}».", field.label),
            });
        }
        return;
    }

    match field.kind {
        FieldKind::Text => {}
        FieldKind::PositiveInt | FieldKind::OptionalPositiveInt => match value.parse::<u32>() {
            Ok(0) => errors.push(ImportIssue {
                row: Some(row.line),
                column,
                message: format!("«{}» debe ser mayor que 0.", field.label),
            }),
            Ok(_) => {}
            Err(_) => errors.push(ImportIssue {
                row: Some(row.line),
                column,
                message: format!("El valor «{value}» no es un número entero válido."),
            }),
        },
        FieldKind::List => {
            if field.required && split_list(value).is_empty() {
                errors.push(ImportIssue {
                    row: Some(row.line),
                    column,
                    message: format!(
                        "Indicá al menos un valor en «{}» separado por punto y coma (;).",
                        field.label
                    ),
                });
            }
        }
    }

}

struct ResolvedCommand {
    target: ImportTarget,
    headers: Vec<&'static str>,
    rows: Vec<TableRow>,
    provenance: Vec<(&'static str, String, usize)>,
}

struct NewArea {
    id: String,
    name: String,
    row: usize,
}

fn resolve_teachers(
    workspace: &Workspace,
    schema: &DatasetSchema,
    records: &[RawRecord],
) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut errors = Vec::new();
    let areas_label = schema
        .fields
        .iter()
        .find(|field| field.key == "areas")
        .map(|field| field.label.to_string())
        .unwrap_or_else(|| "Áreas habilitadas".to_string());

    let mut existing_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut existing_by_name: BTreeMap<String, String> = BTreeMap::new();
    for area in &workspace.institution.areas {
        existing_by_id.insert(normalize_key(&area.id), area.id.clone());
        existing_by_name
            .entry(normalize_key(&area.name))
            .or_insert_with(|| area.id.clone());
    }

    let mut new_by_norm: BTreeMap<String, String> = BTreeMap::new();
    let mut new_areas: Vec<NewArea> = Vec::new();
    let mut teacher_rows: Vec<TableRow> = Vec::new();
    let mut teacher_provenance: Vec<(&'static str, String, usize)> = Vec::new();

    for record in records {
        let raw_areas = record.values.get("areas").map(String::as_str).unwrap_or("");
        let tokens = split_list(raw_areas);
        let mut area_ids: Vec<String> = Vec::new();

        for token in tokens {
            let normalized = normalize_key(&token);
            let resolved = existing_by_id
                .get(&normalized)
                .or_else(|| existing_by_name.get(&normalized))
                .or_else(|| new_by_norm.get(&normalized))
                .cloned();

            let area_id = if let Some(id) = resolved {
                id
            } else {
                let slug = slugify(&token);
                if slug.is_empty() {
                    errors.push(ImportIssue {
                        row: Some(record.line),
                        column: Some(areas_label.clone()),
                        message: format!("No se pudo derivar un área válida de «{token}»."),
                    });
                    continue;
                }
                let id = if let Some(existing_id) = existing_by_id.get(&slug) {
                    existing_id.clone()
                } else if let Some(existing) = new_areas.iter().find(|area| area.id == slug) {
                    existing.id.clone()
                } else {
                    new_areas.push(NewArea {
                        id: slug.clone(),
                        name: token.clone(),
                        row: record.line,
                    });
                    slug
                };
                new_by_norm.insert(normalized, id.clone());
                id
            };

            if !area_ids.contains(&area_id) {
                area_ids.push(area_id);
            }
        }

        if area_ids.is_empty() {
            continue;
        }

        let code = record.values.get("codigo").cloned().unwrap_or_default();
        let name = record.values.get("nombre").cloned().unwrap_or_default();
        let max_load = record
            .values
            .get("carga_maxima")
            .cloned()
            .unwrap_or_default();

        teacher_rows.push(TableRow {
            line: record.line,
            fields: vec![code.clone(), name, area_ids.join(";"), max_load],
        });
        teacher_provenance.push(("teacher", code, record.line));
    }

    let mut commands = Vec::new();
    if !new_areas.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Areas,
            headers: vec!["id", "name"],
            rows: new_areas
                .iter()
                .map(|area| TableRow {
                    line: area.row,
                    fields: vec![area.id.clone(), area.name.clone()],
                })
                .collect(),
            provenance: new_areas
                .iter()
                .map(|area| ("area", area.id.clone(), area.row))
                .collect(),
        });
    }
    if !teacher_rows.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Teachers,
            headers: vec!["id", "name", "areas", "max_weekly_periods"],
            rows: teacher_rows,
            provenance: teacher_provenance,
        });
    }

    (commands, errors)
}

fn resolve_spaces(records: &[RawRecord]) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut rows = Vec::new();
    let mut provenance = Vec::new();
    let mut errors = Vec::new();
    let column = schema_field_label("spaces", "tipo").unwrap_or_else(|| "Tipo".to_string());

    for record in records {
        let code = record.values.get("codigo").cloned().unwrap_or_default();
        let name = record.values.get("nombre").cloned().unwrap_or_default();
        let capacity = record
            .values
            .get("capacidad")
            .cloned()
            .unwrap_or_default();
        let raw_kind = record.values.get("tipo").map(String::as_str).unwrap_or("");
        let kind = match SpaceKind::parse(raw_kind) {
            Ok(kind) => kind,
            Err(error) => {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(column.clone()),
                    message: error.to_string(),
                });
                continue;
            }
        };

        rows.push(TableRow {
            line: record.line,
            fields: vec![code.clone(), name, capacity, kind.slug().to_string()],
        });
        provenance.push(("space", code, record.line));
    }

    (
        vec![ResolvedCommand {
            target: ImportTarget::Spaces,
            headers: vec!["id", "name", "capacity", "kind"],
            rows,
            provenance,
        }],
        errors,
    )
}

fn schema_field_label(schema_id: &str, key: &str) -> Option<String> {
    find_schema(schema_id)?
        .fields
        .iter()
        .find(|field| field.key == key)
        .map(|field| field.label.to_string())
}




fn resolve_planning(
    workspace: &Workspace,
    schema: &DatasetSchema,
    records: &[RawRecord],
) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut errors = Vec::new();
    let area_label = schema
        .fields
        .iter()
        .find(|field| field.key == "area")
        .map(|field| field.label.to_string())
        .unwrap_or_else(|| "Área".to_string());
    let code_label = schema
        .fields
        .iter()
        .find(|field| field.key == "codigo")
        .map(|field| field.label.to_string())
        .unwrap_or_else(|| "Código materia".to_string());

    let mut existing_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut existing_by_name: BTreeMap<String, String> = BTreeMap::new();
    for area in &workspace.institution.areas {
        existing_by_id.insert(normalize_key(&area.id), area.id.clone());
        existing_by_name
            .entry(normalize_key(&area.name))
            .or_insert_with(|| area.id.clone());
    }

    let mut new_by_norm: BTreeMap<String, String> = BTreeMap::new();
    let mut new_areas: Vec<NewArea> = Vec::new();
    let mut subjects: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    let mut subject_provenance: Vec<(&'static str, String, usize)> = Vec::new();
    let mut demand_rows: Vec<TableRow> = Vec::new();
    let mut demand_provenance: Vec<(&'static str, String, usize)> = Vec::new();

    for record in records {
        let raw_area = record.values.get("area").map(String::as_str).unwrap_or("");
        let normalized = normalize_key(raw_area);
        let area_id = if let Some(id) = existing_by_id
            .get(&normalized)
            .or_else(|| existing_by_name.get(&normalized))
            .or_else(|| new_by_norm.get(&normalized))
            .cloned()
        {
            id
        } else {
            let slug = slugify(raw_area);
            if slug.is_empty() {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(area_label.clone()),
                    message: format!("No se pudo derivar un área válida de «{raw_area}»."),
                });
                continue;
            }
            new_by_norm.insert(normalized, slug.clone());
            new_areas.push(NewArea {
                id: slug.clone(),
                name: raw_area.trim().to_string(),
                row: record.line,
            });
            slug
        };

        let code = record.values.get("codigo").cloned().unwrap_or_default();
        let name = record.values.get("nombre").cloned().unwrap_or_default();
        let periods = record.values.get("periodos").cloned().unwrap_or_default();
        let required_kind = record
            .values
            .get("tipo_espacio")
            .cloned()
            .unwrap_or_default();
        let shift = record.values.get("turno").cloned().unwrap_or_default();
        let students = record.values.get("estudiantes").cloned().unwrap_or_default();

        let subject_fields = vec![
            code.clone(),
            name.clone(),
            area_id.clone(),
            periods.clone(),
            required_kind.clone(),
        ];

        match subjects.get(&code) {
            Some((first_line, existing)) if *existing != subject_fields => {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(code_label.clone()),
                    message: format!(
                        "Los datos de la materia «{code}» no coinciden con los de la fila {first_line}."
                    ),
                });
            }
            Some(_) => {}
            None => {
                subjects.insert(code.clone(), (record.line, subject_fields));
                subject_provenance.push(("subject", code.clone(), record.line));
            }
        }

        demand_rows.push(TableRow {
            line: record.line,
            fields: vec![code.clone(), shift.clone(), students],
        });
        demand_provenance.push(("demand", format!("{code}:{shift}"), record.line));
    }

    let mut commands = Vec::new();
    if !new_areas.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Areas,
            headers: vec!["id", "name"],
            rows: new_areas
                .iter()
                .map(|area| TableRow {
                    line: area.row,
                    fields: vec![area.id.clone(), area.name.clone()],
                })
                .collect(),
            provenance: new_areas
                .iter()
                .map(|area| ("area", area.id.clone(), area.row))
                .collect(),
        });
    }
    if !subjects.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Subjects,
            headers: vec!["id", "name", "area_id", "weekly_periods", "required_kind"],
            rows: subjects
                .values()
                .map(|(line, fields)| TableRow {
                    line: *line,
                    fields: fields.clone(),
                })
                .collect(),
            provenance: subject_provenance,
        });
    }
    if !demand_rows.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Demands,
            headers: vec!["subject_id", "shift", "students"],
            rows: demand_rows,
            provenance: demand_provenance,
        });
    }

    (commands, errors)
}

fn resolve_subjects(
    workspace: &Workspace,
    schema: &DatasetSchema,
    records: &[RawRecord],
) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut errors = Vec::new();
    let area_label = schema
        .fields
        .iter()
        .find(|field| field.key == "area")
        .map(|field| field.label.to_string())
        .unwrap_or_else(|| "Área".to_string());

    let mut existing_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut existing_by_name: BTreeMap<String, String> = BTreeMap::new();
    for area in &workspace.institution.areas {
        existing_by_id.insert(normalize_key(&area.id), area.id.clone());
        existing_by_name
            .entry(normalize_key(&area.name))
            .or_insert_with(|| area.id.clone());
    }

    let mut new_by_norm: BTreeMap<String, String> = BTreeMap::new();
    let mut new_areas: Vec<NewArea> = Vec::new();
    let mut subject_rows: Vec<TableRow> = Vec::new();
    let mut subject_provenance: Vec<(&'static str, String, usize)> = Vec::new();

    for record in records {
        let raw_area = record.values.get("area").map(String::as_str).unwrap_or("");
        let normalized = normalize_key(raw_area);
        let area_id = if let Some(id) = existing_by_id
            .get(&normalized)
            .or_else(|| existing_by_name.get(&normalized))
            .or_else(|| new_by_norm.get(&normalized))
            .cloned()
        {
            id
        } else {
            let slug = slugify(raw_area);
            if slug.is_empty() {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(area_label.clone()),
                    message: format!("No se pudo derivar un área válida de «{raw_area}»."),
                });
                continue;
            }
            new_by_norm.insert(normalized, slug.clone());
            new_areas.push(NewArea {
                id: slug.clone(),
                name: raw_area.trim().to_string(),
                row: record.line,
            });
            slug
        };

        let code = record.values.get("codigo").cloned().unwrap_or_default();
        let name = record.values.get("nombre").cloned().unwrap_or_default();
        let periods = record.values.get("periodos").cloned().unwrap_or_default();
        let raw_kind = record
            .values
            .get("tipo_espacio")
            .map(String::as_str)
            .unwrap_or("");
        let required_kind = if raw_kind.trim().is_empty() {
            SpaceKind::default()
        } else {
            match SpaceKind::parse(raw_kind) {
                Ok(kind) => kind,
                Err(error) => {
                    let column = schema
                        .fields
                        .iter()
                        .find(|field| field.key == "tipo_espacio")
                        .map(|field| field.label.to_string())
                        .unwrap_or_else(|| "Tipo de espacio".to_string());
                    errors.push(ImportIssue {
                        row: Some(record.line),
                        column: Some(column),
                        message: error.to_string(),
                    });
                    continue;
                }
            }
        };

        subject_rows.push(TableRow {
            line: record.line,
            fields: vec![
                code.clone(),
                name,
                area_id,
                periods,
                required_kind.slug().to_string(),
            ],
        });
        subject_provenance.push(("subject", code, record.line));
    }

    let mut commands = Vec::new();
    if !new_areas.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Areas,
            headers: vec!["id", "name"],
            rows: new_areas
                .iter()
                .map(|area| TableRow {
                    line: area.row,
                    fields: vec![area.id.clone(), area.name.clone()],
                })
                .collect(),
            provenance: new_areas
                .iter()
                .map(|area| ("area", area.id.clone(), area.row))
                .collect(),
        });
    }
    if !subject_rows.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Subjects,
            headers: vec!["id", "name", "area_id", "weekly_periods", "required_kind"],
            rows: subject_rows,
            provenance: subject_provenance,
        });
    }

    (commands, errors)
}

struct PendingCurriculumRecord {
    line: usize,
    program_id: String,
    subject_id: String,
    level: u32,
    prerequisites_raw: String,
}

struct PendingProgram {
    id: String,
    name: String,
    plan_name: String,
    term_label: String,
    term_count: u32,
    row: usize,
}

fn resolve_curriculum(
    workspace: &Workspace,
    schema: &DatasetSchema,
    records: &[RawRecord],
) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut errors = Vec::new();
    let area_label =
        schema_field_label("curriculum", "area").unwrap_or_else(|| "Área".to_string());
    let code_label =
        schema_field_label("curriculum", "materia").unwrap_or_else(|| "Código materia".to_string());
    let plan_label =
        schema_field_label("curriculum", "plan").unwrap_or_else(|| "Plan".to_string());
    let term_label_column =
        schema_field_label("curriculum", "tipo_periodo").unwrap_or_else(|| "Tipo de período".to_string());
    let prerequisite_label =
        schema_field_label("curriculum", "prerrequisitos").unwrap_or_else(|| "Prerrequisitos".to_string());

    let mut area_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut area_by_name: BTreeMap<String, String> = BTreeMap::new();
    for area in &workspace.institution.areas {
        area_by_id.insert(normalize_key(&area.id), area.id.clone());
        area_by_name
            .entry(normalize_key(&area.name))
            .or_insert_with(|| area.id.clone());
    }

    let mut new_areas_by_norm: BTreeMap<String, String> = BTreeMap::new();
    let mut new_areas: Vec<NewArea> = Vec::new();
    let mut subject_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut subject_by_name: BTreeMap<String, String> = BTreeMap::new();
    for subject in &workspace.institution.subjects {
        subject_by_id.insert(normalize_key(&subject.id), subject.id.clone());
        subject_by_name
            .entry(normalize_key(&subject.name))
            .or_insert_with(|| subject.id.clone());
    }
    let mut subjects: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    let mut subject_provenance: Vec<(&'static str, String, usize)> = Vec::new();

    let mut program_by_id: BTreeMap<String, String> = BTreeMap::new();
    let mut program_by_name: BTreeMap<String, String> = BTreeMap::new();
    for program in &workspace.institution.programs {
        program_by_id.insert(normalize_key(&program.id), program.id.clone());
        program_by_name
            .entry(normalize_key(&program.name))
            .or_insert_with(|| program.id.clone());
    }
    let mut programs_in_import: BTreeMap<String, PendingProgram> = BTreeMap::new();
    let mut pending: Vec<PendingCurriculumRecord> = Vec::new();
    let mut seen_entries: BTreeMap<(String, String), usize> = BTreeMap::new();

    for record in records {
        let raw_career = record.values.get("carrera").map(String::as_str).unwrap_or("");
        let normalized_career = normalize_key(raw_career);
        let program_id = if let Some(id) = program_by_id
            .get(&normalized_career)
            .or_else(|| program_by_name.get(&normalized_career))
            .cloned()
        {
            id
        } else {
            let slug = slugify(raw_career);
            if slug.is_empty() {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(schema_field_label("curriculum", "carrera").unwrap_or_else(|| "Carrera".to_string())),
                    message: format!("No se pudo derivar una carrera válida de «{raw_career}»."),
                });
                continue;
            }
            program_by_id.insert(normalized_career.clone(), slug.clone());
            program_by_name.insert(normalized_career.clone(), slug.clone());
            slug
        };

        let plan_name = record.values.get("plan").cloned().unwrap_or_default();
        let raw_term_label = record
            .values
            .get("tipo_periodo")
            .map(String::as_str)
            .unwrap_or("")
            .trim();
        let term_label = if raw_term_label.is_empty() {
            "Cuatrimestre"
        } else {
            raw_term_label
        };
        let level = record
            .values
            .get("periodo")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);

        match programs_in_import.get_mut(&program_id) {
            Some(existing) => {
                if normalize_key(&existing.plan_name) != normalize_key(&plan_name) {
                    errors.push(ImportIssue {
                        row: Some(record.line),
                        column: Some(plan_label.clone()),
                        message: format!(
                            "El plan «{plan_name}» no coincide con el de la fila {} para la carrera «{raw_career}».",
                            existing.row
                        ),
                    });
                }
                if normalize_key(&existing.term_label) != normalize_key(term_label) {
                    errors.push(ImportIssue {
                        row: Some(record.line),
                        column: Some(term_label_column.clone()),
                        message: format!(
                            "El tipo de período «{term_label}» no coincide con el de la fila {} para la carrera «{raw_career}».",
                            existing.row
                        ),
                    });
                }
                existing.term_count = existing.term_count.max(level);
            }
            None => {
                let existing_term_count = workspace
                    .institution
                    .program(&program_id)
                    .map(|program| program.term_count)
                    .unwrap_or(1);
                programs_in_import.insert(
                    program_id.clone(),
                    PendingProgram {
                        id: program_id.clone(),
                        name: raw_career.trim().to_string(),
                        plan_name,
                        term_label: term_label.to_string(),
                        term_count: existing_term_count.max(level),
                        row: record.line,
                    },
                );
            }
        }

        let raw_area = record.values.get("area").map(String::as_str).unwrap_or("");
        let normalized_area = normalize_key(raw_area);
        let area_id = if let Some(id) = area_by_id
            .get(&normalized_area)
            .or_else(|| area_by_name.get(&normalized_area))
            .or_else(|| new_areas_by_norm.get(&normalized_area))
            .cloned()
        {
            id
        } else {
            let slug = slugify(raw_area);
            if slug.is_empty() {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(area_label.clone()),
                    message: format!("No se pudo derivar un área válida de «{raw_area}»."),
                });
                continue;
            }
            let id = if let Some(existing_id) = area_by_id.get(&slug) {
                existing_id.clone()
            } else if let Some(existing) = new_areas.iter().find(|area| area.id == slug) {
                existing.id.clone()
            } else {
                new_areas.push(NewArea {
                    id: slug.clone(),
                    name: raw_area.trim().to_string(),
                    row: record.line,
                });
                slug
            };
            new_areas_by_norm.insert(normalized_area, id.clone());
            id
        };

        let code = record.values.get("materia").cloned().unwrap_or_default();
        let name = record.values.get("nombre").cloned().unwrap_or_default();
        let periods = record.values.get("periodos").cloned().unwrap_or_default();
        let raw_kind = record
            .values
            .get("tipo_espacio")
            .map(String::as_str)
            .unwrap_or("");
        let required_kind = if raw_kind.trim().is_empty() {
            SpaceKind::default()
        } else {
            match SpaceKind::parse(raw_kind) {
                Ok(kind) => kind,
                Err(error) => {
                    let column = schema
                        .fields
                        .iter()
                        .find(|field| field.key == "tipo_espacio")
                        .map(|field| field.label.to_string())
                        .unwrap_or_else(|| "Tipo de espacio".to_string());
                    errors.push(ImportIssue {
                        row: Some(record.line),
                        column: Some(column),
                        message: error.to_string(),
                    });
                    continue;
                }
            }
        };
        let subject_fields = vec![
            code.clone(),
            name.clone(),
            area_id,
            periods,
            required_kind.slug().to_string(),
        ];
        match subjects.get(&code) {
            Some((first_line, existing)) if *existing != subject_fields => {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(code_label.clone()),
                    message: format!(
                        "Los datos de la materia «{code}» no coinciden con los de la fila {first_line}."
                    ),
                });
            }
            Some(_) => {}
            None => {
                subjects.insert(code.clone(), (record.line, subject_fields));
                subject_provenance.push(("subject", code.clone(), record.line));
                subject_by_id.insert(normalize_key(&code), code.clone());
                subject_by_name
                    .entry(normalize_key(&name))
                    .or_insert_with(|| code.clone());
            }
        }

        let entry_key = (program_id.clone(), code.clone());
        if let Some(first_line) = seen_entries.get(&entry_key) {
            errors.push(ImportIssue {
                row: Some(record.line),
                column: Some(code_label.clone()),
                message: format!(
                    "La materia «{code}» está repetida en la carrera «{raw_career}» (ya aparece en la fila {first_line})."
                ),
            });
            continue;
        }
        seen_entries.insert(entry_key, record.line);

        if level == 0 {
            errors.push(ImportIssue {
                row: Some(record.line),
                column: Some(schema_field_label("curriculum", "periodo").unwrap_or_else(|| "Período".to_string())),
                message: "El período debe ser un número mayor que 0.".to_string(),
            });
            continue;
        }

        pending.push(PendingCurriculumRecord {
            line: record.line,
            program_id,
            subject_id: code,
            level,
            prerequisites_raw: record
                .values
                .get("prerrequisitos")
                .cloned()
                .unwrap_or_default(),
        });
    }

    let mut plan_subjects: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
    for entry in &workspace.institution.curriculum {
        plan_subjects
            .entry(entry.program_id.clone())
            .or_default()
            .insert(entry.subject_id.clone());
    }
    for record in &pending {
        plan_subjects
            .entry(record.program_id.clone())
            .or_default()
            .insert(record.subject_id.clone());
    }

    let mut curriculum_rows = Vec::new();
    let mut curriculum_provenance: Vec<(&'static str, String, usize)> = Vec::new();
    for record in &pending {
        let mut prerequisites = Vec::new();
        for token in split_list(&record.prerequisites_raw) {
            let normalized = normalize_key(&token);
            let resolved = subject_by_id
                .get(&normalized)
                .or_else(|| subject_by_name.get(&normalized))
                .cloned();
            let Some(prerequisite_id) = resolved else {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(prerequisite_label.clone()),
                    message: format!(
                        "El prerrequisito «{token}» no corresponde a ninguna materia del catálogo ni de la planilla."
                    ),
                });
                continue;
            };
            if prerequisite_id == record.subject_id {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(prerequisite_label.clone()),
                    message: format!(
                        "La materia «{}» no puede ser su propio prerrequisito.",
                        record.subject_id
                    ),
                });
                continue;
            }
            let belongs = plan_subjects
                .get(&record.program_id)
                .is_some_and(|subjects| subjects.contains(&prerequisite_id));
            if !belongs {
                errors.push(ImportIssue {
                    row: Some(record.line),
                    column: Some(prerequisite_label.clone()),
                    message: format!(
                        "El prerrequisito «{token}» no pertenece al plan de la carrera."
                    ),
                });
                continue;
            }
            if !prerequisites.contains(&prerequisite_id) {
                prerequisites.push(prerequisite_id);
            }
        }
        curriculum_rows.push(TableRow {
            line: record.line,
            fields: vec![
                record.program_id.clone(),
                record.subject_id.clone(),
                record.level.to_string(),
                prerequisites.join(";"),
            ],
        });
        curriculum_provenance.push((
            "curriculum",
            format!("{}:{}", record.program_id, record.subject_id),
            record.line,
        ));
    }

    let mut commands = Vec::new();
    if !new_areas.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Areas,
            headers: vec!["id", "name"],
            rows: new_areas
                .iter()
                .map(|area| TableRow {
                    line: area.row,
                    fields: vec![area.id.clone(), area.name.clone()],
                })
                .collect(),
            provenance: new_areas
                .iter()
                .map(|area| ("area", area.id.clone(), area.row))
                .collect(),
        });
    }
    if !subjects.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Subjects,
            headers: vec!["id", "name", "area_id", "weekly_periods", "required_kind"],
            rows: subjects
                .values()
                .map(|(line, fields)| TableRow {
                    line: *line,
                    fields: fields.clone(),
                })
                .collect(),
            provenance: subject_provenance,
        });
    }
    if !programs_in_import.is_empty() {
        let program_rows: Vec<TableRow> = programs_in_import
            .values()
            .map(|program| TableRow {
                line: program.row,
                fields: vec![
                    program.id.clone(),
                    program.name.clone(),
                    program.plan_name.clone(),
                    program.term_label.clone(),
                    program.term_count.to_string(),
                ],
            })
            .collect();
        let program_provenance: Vec<(&'static str, String, usize)> = programs_in_import
            .values()
            .map(|program| ("program", program.id.clone(), program.row))
            .collect();
        commands.push(ResolvedCommand {
            target: ImportTarget::Programs,
            headers: vec!["id", "name", "plan_name", "term_label", "term_count"],
            rows: program_rows,
            provenance: program_provenance,
        });
    }
    if !curriculum_rows.is_empty() {
        commands.push(ResolvedCommand {
            target: ImportTarget::Curriculum,
            headers: vec!["program_id", "subject_id", "level", "prerequisites"],
            rows: curriculum_rows,
            provenance: curriculum_provenance,
        });
    }

    (commands, errors)
}

fn resolve_demands(records: &[RawRecord]) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut rows = Vec::new();
    let mut provenance = Vec::new();

    for record in records {
        let subject = record.values.get("materia").cloned().unwrap_or_default();
        let shift = record.values.get("turno").cloned().unwrap_or_default();
        let students = record
            .values
            .get("estudiantes")
            .cloned()
            .unwrap_or_default();

        rows.push(TableRow {
            line: record.line,
            fields: vec![subject.clone(), shift.clone(), students],
        });
        provenance.push(("demand", format!("{subject}:{shift}"), record.line));
    }

    (
        vec![ResolvedCommand {
            target: ImportTarget::Demands,
            headers: vec!["subject_id", "shift", "students"],
            rows,
            provenance,
        }],
        Vec::new(),
    )
}


fn resolve_enrollments(records: &[RawRecord]) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut rows = Vec::new();
    let mut provenance = Vec::new();

    for record in records {
        let group = record.values.get("grupo").cloned().unwrap_or_default();
        let enrolled = record
            .values
            .get("inscriptos")
            .cloned()
            .unwrap_or_default();
        rows.push(TableRow {
            line: record.line,
            fields: vec![group.clone(), enrolled],
        });
        provenance.push(("group", group, record.line));
    }

    (
        vec![ResolvedCommand {
            target: ImportTarget::Enrollments,
            headers: vec!["group_id", "enrolled_students"],
            rows,
            provenance,
        }],
        Vec::new(),
    )
}


fn resolve_availability(records: &[RawRecord]) -> (Vec<ResolvedCommand>, Vec<ImportIssue>) {
    let mut rows = Vec::new();
    let mut provenance = Vec::new();

    for record in records {
        let resource = record.values.get("recurso").cloned().unwrap_or_default();
        let code = record.values.get("codigo").cloned().unwrap_or_default();
        let windows = record.values.get("ventanas").cloned().unwrap_or_default();
        rows.push(TableRow {
            line: record.line,
            fields: vec![resource, code.clone(), windows],
        });
        provenance.push(("teacher", code.clone(), record.line));
        provenance.push(("space", code, record.line));
    }

    (
        vec![ResolvedCommand {
            target: ImportTarget::Availability,
            headers: vec!["resource_type", "code", "windows"],
            rows,
            provenance,
        }],
        Vec::new(),
    )
}

fn origin_reference(schema: &DatasetSchema, input: &DatasetInput<'_>) -> String {
    let reference = input
        .source_reference
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let file_name = input
        .file_name
        .map(str::trim)
        .filter(|value| !value.is_empty());

    match (reference, file_name) {
        (Some(reference), Some(file_name)) => format!("{reference} · {file_name}"),
        (Some(reference), None) => reference.to_string(),
        (None, Some(file_name)) => file_name.to_string(),
        (None, None) => format!("conjunto «{}»", schema.title),
    }
}

fn row_record(
    schema: &DatasetSchema,
    origin: &str,
    sheet: &str,
    line: usize,
) -> ProvenanceRecord {
    ProvenanceRecord {
        source: DataSource {
            kind: DataSourceKind::InstitutionalDocument,
            reference: Some(origin.to_string()),
        },
        confidence: ConfidenceLevel::High,
        note: Some(format!(
            "Importado desde el conjunto «{}» (hoja «{sheet}», fila {line}).",
            schema.title
        )),
    }
}

fn apply_commands(
    workspace: &Workspace,
    schema: &DatasetSchema,
    sheet: &str,
    input: &DatasetInput<'_>,
    commands: &[ResolvedCommand],
    mut warnings: Vec<String>,
) -> Result<DatasetImportOutcome, DatasetError> {
    let origin = origin_reference(schema, input);
    let generic_record = ProvenanceRecord {
        source: DataSource {
            kind: DataSourceKind::InstitutionalDocument,
            reference: Some(origin.clone()),
        },
        confidence: ConfidenceLevel::High,
        note: Some(format!(
            "Importado desde el conjunto «{}» (hoja «{sheet}»).",
            schema.title
        )),
    };

    let mut candidate = workspace.clone();
    let mut changes: Vec<ProjectedChange> = Vec::new();
    let mut row_map: BTreeMap<(&'static str, String), usize> = BTreeMap::new();

    for command in commands {
        let columns: BTreeMap<String, usize> = command
            .headers
            .iter()
            .enumerate()
            .map(|(index, header)| ((*header).to_string(), index))
            .collect();
        let outcome = import_rows(
            &candidate,
            command.target,
            &columns,
            &command.rows,
            &generic_record,
        );
        if !outcome.errors.is_empty() {
            return Ok(outcome_with_errors(
                schema,
                workspace,
                outcome.errors,
                warnings,
            ));
        }
        candidate = outcome.workspace;
        changes.extend(outcome.changes);
        for (entity, id, line) in &command.provenance {
            row_map.insert((*entity, id.clone()), *line);
        }
    }

    if changes.is_empty() {
        warnings.push("No hay cambios: las filas ya coinciden con los datos actuales.".to_string());
    } else {
        for change in &changes {
            if let Some(line) = row_map.get(&(change.entity, change.id.clone())) {
                candidate.provenance.insert(
                    ProvenanceKey::entity(change.entity, &change.id),
                    row_record(schema, &origin, sheet, *line),
                );
            }
        }
    }

    Ok(DatasetImportOutcome {
        dataset: schema.id.to_string(),
        changes,
        warnings,
        errors: Vec::new(),
        workspace: candidate,
    })
}
