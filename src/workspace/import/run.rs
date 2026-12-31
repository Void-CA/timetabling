use std::collections::BTreeMap;

use crate::institution::validation::Validator;
use crate::workspace::model::Workspace;
use crate::workspace::provenance::ProvenanceRecord;

use super::apply::{
    apply_area, apply_availability, apply_curriculum_entry, apply_demand, apply_enrollment,
    apply_program, apply_space, apply_subject, apply_teacher,
};
use super::options::{ImportIssue, ImportOptions};
use super::outcome::ImportOutcome;
use super::provenance::import_record;
use super::schema::column_index;
use super::table::{detect_delimiter, parse_rows};
use super::target::ImportTarget;

/// Fila ya normalizada de una tabla de importación.
///
/// `line` es la fila del archivo original para que los diagnósticos puedan
/// señalar el origen aunque la tabla se construya en otra capa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TableRow {
    pub line: usize,
    pub fields: Vec<String>,
}

/// Importa una tabla CSV/TSV en el workspace como operación de upsert.
///
/// No elimina entidades ausentes. Si hay errores de formato o del modelo no
/// aplica cambios y devuelve el workspace original junto con los errores.
pub fn import_table(workspace: &Workspace, options: &ImportOptions) -> ImportOutcome {
    let record = import_record(options);
    let delimiter = detect_delimiter(&options.format, &options.content);
    let rows = match parse_rows(&options.content, delimiter) {
        Ok(rows) => rows,
        Err(issue) => {
            return ImportOutcome {
                target: options.target,
                changes: Vec::new(),
                warnings: Vec::new(),
                errors: vec![issue],
                workspace: workspace.clone(),
            };
        }
    };

    if rows.is_empty() {
        return ImportOutcome {
            target: options.target,
            changes: Vec::new(),
            warnings: Vec::new(),
            errors: vec![ImportIssue {
                row: Some(1),
                column: None,
                message: "la tabla está vacía".to_string(),
            }],
            workspace: workspace.clone(),
        };
    }

    let (header_line, header_fields) = &rows[0];
    let mut errors = Vec::new();
    let columns = column_index(options.target, *header_line, header_fields, &mut errors);

    if !errors.is_empty() {
        return ImportOutcome {
            target: options.target,
            changes: Vec::new(),
            warnings: Vec::new(),
            errors,
            workspace: workspace.clone(),
        };
    }

    let width = header_fields.len();
    let mut table_rows = Vec::new();

    for (line, fields) in rows.iter().skip(1) {
        if fields.len() != width {
            errors.push(ImportIssue {
                row: Some(*line),
                column: None,
                message: format!(
                    "la fila tiene {} columnas y se esperaban {width}",
                    fields.len()
                ),
            });
            continue;
        }
        table_rows.push(TableRow {
            line: *line,
            fields: fields.clone(),
        });
    }

    if !errors.is_empty() {
        return ImportOutcome {
            target: options.target,
            changes: Vec::new(),
            warnings: Vec::new(),
            errors,
            workspace: workspace.clone(),
        };
    }

    import_rows(workspace, options.target, &columns, &table_rows, &record)
}

/// Aplica filas ya normalizadas a un destino de importación existente.
///
/// Es la operación que reutiliza la capa de adquisición: no conoce formatos de
/// archivo ni plantillas, solo columnas canónicas y filas con su línea de
/// origen.
pub(crate) fn import_rows(
    workspace: &Workspace,
    target: ImportTarget,
    columns: &BTreeMap<String, usize>,
    rows: &[TableRow],
    record: &ProvenanceRecord,
) -> ImportOutcome {
    let mut errors = Vec::new();
    let mut changes = Vec::new();
    let mut candidate = workspace.clone();

    for row in rows {
        let result = match target {
            ImportTarget::Areas => apply_area(&mut candidate, &row.fields, columns, record),
            ImportTarget::Subjects => apply_subject(&mut candidate, &row.fields, columns, record),
            ImportTarget::Programs => apply_program(&mut candidate, &row.fields, columns, record),
            ImportTarget::Curriculum => {
                apply_curriculum_entry(&mut candidate, &row.fields, columns, record)
            }
            ImportTarget::Spaces => apply_space(&mut candidate, &row.fields, columns, record),
            ImportTarget::Teachers => apply_teacher(&mut candidate, &row.fields, columns, record),
            ImportTarget::Demands => apply_demand(&mut candidate, &row.fields, columns, record),
            ImportTarget::Enrollments => {
                apply_enrollment(&mut candidate, &row.fields, columns, record)
            }
            ImportTarget::Availability => {
                apply_availability(&mut candidate, &row.fields, columns, record)
            }
        };

        match result {
            Ok(mut row_changes) => changes.append(&mut row_changes),
            Err(mut issue) => {
                issue.row = Some(row.line);
                errors.push(issue);
            }
        }
    }

    if errors.is_empty() {
        for error in Validator::validate_model(&candidate.institution) {
            errors.push(ImportIssue {
                row: None,
                column: None,
                message: error.to_string(),
            });
        }
    }

    if !errors.is_empty() {
        return ImportOutcome {
            target,
            changes,
            warnings: Vec::new(),
            errors,
            workspace: workspace.clone(),
        };
    }

    let mut warnings = Vec::new();
    if changes.is_empty() {
        warnings.push("No hay cambios: las filas ya coinciden con los datos actuales.".to_string());
    }

    ImportOutcome {
        target,
        changes,
        warnings,
        errors,
        workspace: candidate,
    }
}
