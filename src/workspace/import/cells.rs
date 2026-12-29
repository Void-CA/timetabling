use std::collections::BTreeMap;

use super::options::ImportIssue;

pub(crate) fn cell<'a>(
    columns: &BTreeMap<String, usize>,
    fields: &'a [String],
    column: &str,
) -> &'a str {
    columns
        .get(column)
        .and_then(|index| fields.get(*index))
        .map(String::as_str)
        .unwrap_or("")
        .trim()
}

pub(crate) fn parse_u32(value: &str, column: &str) -> Result<u32, ImportIssue> {
    value.parse::<u32>().map_err(|_| ImportIssue {
        row: None,
        column: Some(column.to_string()),
        message: format!("valor entero inválido: '{value}'"),
    })
}

pub(crate) fn parse_optional_u32(value: &str, column: &str) -> Result<Option<u32>, ImportIssue> {
    if value.trim().is_empty() {
        Ok(None)
    } else {
        parse_u32(value, column).map(Some)
    }
}

pub(crate) fn parse_bool(value: &str, column: &str) -> Result<bool, ImportIssue> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "false" | "0" | "no" | "n" => Ok(false),
        "true" | "1" | "yes" | "si" | "sí" | "s" => Ok(true),
        _ => Err(ImportIssue {
            row: None,
            column: Some(column.to_string()),
            message: format!("valor booleano inválido: '{value}' (usá true/false)"),
        }),
    }
}

pub(crate) fn parse_list(value: &str) -> Vec<String> {
    value
        .split(['|', ';'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}
