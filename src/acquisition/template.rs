use rust_xlsxwriter::{Format, Workbook};

use super::schema::{DATA_SHEET, DatasetSchema, EXAMPLE_SHEET, INSTRUCTIONS_SHEET};

/// Genera la plantilla XLSX del conjunto a partir de su esquema.
///
/// Hojas:
/// - `Datos`: encabezados visibles para completar.
/// - `Ejemplo`: filas de ejemplo (el importador no lee esta hoja).
/// - `Instrucciones`: ayuda por columna y notas del conjunto.
pub fn render_template(schema: &DatasetSchema) -> Result<Vec<u8>, String> {
    let mut workbook = Workbook::new();
    let header_format = Format::new().set_bold();

    {
        let sheet = workbook.add_worksheet();
        sheet
            .set_name(DATA_SHEET)
            .map_err(|error| error.to_string())?;
        for (column, field) in schema.fields.iter().enumerate() {
            let column = column as u16;
            sheet
                .write_string_with_format(0, column, field.label, &header_format)
                .map_err(|error| error.to_string())?;
            sheet
                .set_column_width(column, column_width(field.label))
                .map_err(|error| error.to_string())?;
        }
        sheet
            .set_freeze_panes(1, 0)
            .map_err(|error| error.to_string())?;
    }

    {
        let sheet = workbook.add_worksheet();
        sheet
            .set_name(EXAMPLE_SHEET)
            .map_err(|error| error.to_string())?;
        for (column, field) in schema.fields.iter().enumerate() {
            let column = column as u16;
            sheet
                .write_string_with_format(0, column, field.label, &header_format)
                .map_err(|error| error.to_string())?;
            sheet
                .set_column_width(column, column_width(field.label))
                .map_err(|error| error.to_string())?;
        }
        for (row, example) in schema.examples.iter().enumerate() {
            for (column, value) in example.iter().enumerate() {
                sheet
                    .write_string((row + 1) as u32, column as u16, *value)
                    .map_err(|error| error.to_string())?;
            }
        }
    }

    {
        let title_format = Format::new().set_bold();
        let sheet = workbook.add_worksheet();
        sheet
            .set_name(INSTRUCTIONS_SHEET)
            .map_err(|error| error.to_string())?;
        sheet
            .set_column_width(0, 34)
            .map_err(|error| error.to_string())?;
        sheet
            .set_column_width(1, 14)
            .map_err(|error| error.to_string())?;
        sheet
            .set_column_width(2, 86)
            .map_err(|error| error.to_string())?;

        sheet
            .write_string_with_format(
                0,
                0,
                format!("Plantilla de {}", schema.title),
                &title_format,
            )
            .map_err(|error| error.to_string())?;
        sheet
            .write_string(1, 0, schema.description)
            .map_err(|error| error.to_string())?;

        let fields_row = 3u32;
        sheet
            .write_string_with_format(fields_row, 0, "Columna", &header_format)
            .map_err(|error| error.to_string())?;
        sheet
            .write_string_with_format(fields_row, 1, "Obligatoria", &header_format)
            .map_err(|error| error.to_string())?;
        sheet
            .write_string_with_format(fields_row, 2, "Ayuda", &header_format)
            .map_err(|error| error.to_string())?;

        for (index, field) in schema.fields.iter().enumerate() {
            let row = fields_row + 1 + index as u32;
            sheet
                .write_string(row, 0, field.label)
                .map_err(|error| error.to_string())?;
            sheet
                .write_string(row, 1, if field.required { "Sí" } else { "No" })
                .map_err(|error| error.to_string())?;
            sheet
                .write_string(row, 2, field.help)
                .map_err(|error| error.to_string())?;
        }

        let notes_row = fields_row + schema.fields.len() as u32 + 2;
        sheet
            .write_string_with_format(notes_row, 0, "Notas", &title_format)
            .map_err(|error| error.to_string())?;
        for (index, note) in schema.notes.iter().enumerate() {
            sheet
                .write_string(notes_row + 1 + index as u32, 0, *note)
                .map_err(|error| error.to_string())?;
        }
    }

    workbook.save_to_buffer().map_err(|error| error.to_string())
}

fn column_width(label: &str) -> f64 {
    (label.chars().count() as f64 + 6.0).clamp(14.0, 38.0)
}
