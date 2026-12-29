use std::collections::BTreeMap;

use super::options::ImportIssue;
use super::target::ImportTarget;

pub(crate) fn column_index(
    target: ImportTarget,
    header_line: usize,
    header_fields: &[String],
    errors: &mut Vec<ImportIssue>,
) -> BTreeMap<String, usize> {
    let mut columns = BTreeMap::new();

    for (index, header) in header_fields.iter().enumerate() {
        let normalized = header.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            continue;
        }
        if columns.insert(normalized.clone(), index).is_some() {
            errors.push(ImportIssue {
                row: Some(header_line),
                column: Some(normalized),
                message: "columna duplicada en el encabezado".to_string(),
            });
        }
    }

    for required in target.required_columns() {
        if !columns.contains_key(*required) {
            errors.push(ImportIssue {
                row: Some(header_line),
                column: Some((*required).to_string()),
                message: format!("falta la columna obligatoria '{required}'"),
            });
        }
    }

    columns
}
