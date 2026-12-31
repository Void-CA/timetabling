use std::io::Cursor;

use calamine::{Data, Reader, open_workbook_auto_from_rs};

use crate::workspace::ImportIssue;

#[derive(Debug, Clone)]
pub(crate) struct SourceRow {
    pub line: usize,
    pub cells: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct SourceTable {
    pub sheet: String,
    pub header_line: usize,
    pub headers: Vec<String>,
    pub rows: Vec<SourceRow>,
}

fn issue(message: impl Into<String>) -> ImportIssue {
    ImportIssue {
        row: None,
        column: None,
        message: message.into(),
    }
}

pub(crate) fn parse_source(
    bytes: &[u8],
    file_name: Option<&str>,
) -> Result<SourceTable, ImportIssue> {
    if bytes.is_empty() {
        return Err(issue("El archivo está vacío."));
    }

    let looks_xlsx = bytes.starts_with(b"PK\x03\x04")
        || file_name
            .map(|name| {
                name.to_lowercase().ends_with(".xlsx") || name.to_lowercase().ends_with(".xlsm")
            })
            .unwrap_or(false);

    if looks_xlsx {
        parse_xlsx(bytes)
    } else {
        parse_delimited(bytes)
    }
}

fn parse_xlsx(bytes: &[u8]) -> Result<SourceTable, ImportIssue> {
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|error| issue(format!("No se pudo leer el archivo Excel: {error}")))?;
    let names = workbook.sheet_names();
    if names.is_empty() {
        return Err(issue("El archivo Excel no contiene hojas."));
    }

    let preferred = names
        .iter()
        .find(|name| name.trim().eq_ignore_ascii_case(super::schema::DATA_SHEET))
        .cloned();
    let ordered: Vec<String> = preferred
        .into_iter()
        .chain(
            names
                .iter()
                .filter(|name| !name.trim().eq_ignore_ascii_case(super::schema::DATA_SHEET))
                .cloned(),
        )
        .collect();

    for name in ordered {
        let range = match workbook.worksheet_range(&name) {
            Ok(range) => range,
            Err(error) => {
                return Err(issue(format!("No se pudo leer la hoja «{name}»: {error}")));
            }
        };
        let table = table_from_range(&name, &range);
        if let Some(table) = table {
            return Ok(table);
        }
    }

    Err(issue(format!(
        "Ninguna hoja del archivo contiene datos (se esperaba una hoja «{}» con encabezados).",
        super::schema::DATA_SHEET
    )))
}

fn table_from_range(name: &str, range: &calamine::Range<Data>) -> Option<SourceTable> {
    let start_row = range.start().map(|(row, _)| row as usize).unwrap_or(0);
    let mut all_rows: Vec<(usize, Vec<String>)> = Vec::new();

    for (offset, row) in range.rows().enumerate() {
        let line = start_row + offset + 1;
        let mut cells: Vec<String> = row.iter().map(cell_to_string).collect();
        while cells
            .last()
            .map(|cell| cell.trim().is_empty())
            .unwrap_or(false)
        {
            cells.pop();
        }
        if cells.is_empty() {
            continue;
        }
        all_rows.push((line, cells));
    }

    if all_rows.is_empty() {
        return None;
    }

    let (header_line, mut headers) = all_rows.remove(0);
    while headers
        .last()
        .map(|cell| cell.trim().is_empty())
        .unwrap_or(false)
    {
        headers.pop();
    }
    if headers.is_empty() {
        return None;
    }
    let width = headers.len();

    let rows = all_rows
        .into_iter()
        .map(|(line, mut cells)| {
            if cells.len() < width {
                cells.resize(width, String::new());
            }
            SourceRow { line, cells }
        })
        .collect();

    Some(SourceTable {
        sheet: name.to_string(),
        header_line,
        headers,
        rows,
    })
}

fn cell_to_string(data: &Data) -> String {
    match data {
        Data::Empty => String::new(),
        Data::String(value) => value.trim().to_string(),
        Data::Int(value) => value.to_string(),
        Data::Float(value) => {
            if value.fract() == 0.0 && value.abs() < 1e15 {
                format!("{value:.0}")
            } else {
                value.to_string()
            }
        }
        Data::Bool(value) => {
            if *value {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        other => other.to_string().trim().to_string(),
    }
}

fn parse_delimited(bytes: &[u8]) -> Result<SourceTable, ImportIssue> {
    let content = String::from_utf8_lossy(bytes);
    let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
    let delimiter = crate::workspace::import::table::detect_delimiter("auto", content);
    let rows = crate::workspace::import::table::parse_rows(content, delimiter)?;
    if rows.is_empty() {
        return Err(issue("El archivo está vacío."));
    }

    let (header_line, mut headers) = rows[0].clone();
    while headers
        .last()
        .map(|cell| cell.trim().is_empty())
        .unwrap_or(false)
    {
        headers.pop();
    }
    if headers.is_empty() {
        return Err(issue("La primera fila no contiene encabezados."));
    }
    let width = headers.len();

    let data_rows = rows
        .into_iter()
        .skip(1)
        .map(|(line, mut cells)| {
            if cells.len() < width {
                cells.resize(width, String::new());
            }
            SourceRow { line, cells }
        })
        .collect();

    Ok(SourceTable {
        sheet: "CSV/TSV".to_string(),
        header_line,
        headers,
        rows: data_rows,
    })
}
