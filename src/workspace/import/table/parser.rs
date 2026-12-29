use crate::workspace::import::options::ImportIssue;

pub(crate) fn parse_rows(
    content: &str,
    delimiter: char,
) -> Result<Vec<(usize, Vec<String>)>, ImportIssue> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = content.chars().peekable();
    let mut line = 1usize;
    let mut row_line = 1usize;
    let mut touched = false;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                if ch == '\n' {
                    line += 1;
                }
                field.push(ch);
            }
            continue;
        }

        match ch {
            '"' if field.trim().is_empty() && field.is_empty() => {
                in_quotes = true;
                touched = true;
            }
            c if c == delimiter => {
                row.push(field.trim().to_string());
                field.clear();
                touched = true;
            }
            '\r' => {}
            '\n' => {
                line += 1;
                if touched || !field.trim().is_empty() {
                    row.push(field.trim().to_string());
                    let is_blank = row.iter().all(|value| value.trim().is_empty());
                    if !is_blank {
                        rows.push((row_line, std::mem::take(&mut row)));
                    } else {
                        row.clear();
                    }
                }
                field.clear();
                touched = false;
                row_line = line;
            }
            _ => {
                field.push(ch);
                touched = true;
            }
        }
    }

    if in_quotes {
        return Err(ImportIssue {
            row: Some(row_line),
            column: None,
            message: "hay una comilla doble sin cerrar".to_string(),
        });
    }

    if touched || !field.trim().is_empty() {
        row.push(field.trim().to_string());
        if !row.iter().all(|value| value.trim().is_empty()) {
            rows.push((row_line, row));
        }
    }

    Ok(rows)
}
