use rust_xlsxwriter::{Format, Workbook};

use crate::institution::validation::{Validator, resolve_session_span_bounds};
use crate::temporal::Weekday;
use crate::workspace::Workspace;

fn weekday_label(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Monday => "Lunes",
        Weekday::Tuesday => "Martes",
        Weekday::Wednesday => "Miércoles",
        Weekday::Thursday => "Jueves",
        Weekday::Friday => "Viernes",
        Weekday::Saturday => "Sábado",
        Weekday::Sunday => "Domingo",
    }
}

/// Construye el libro XLSX con la oferta inscribible del período.
///
/// Una fila por sesión de cada grupo, con los datos que necesita el sistema de
/// inscripción. Solo se exporta una oferta completa y sin violaciones duras.
pub fn offer_workbook(workspace: &Workspace) -> Result<Vec<u8>, String> {
    let institution = &workspace.institution;
    let validation = Validator::validate_plan(institution, &workspace.plan);

    if !validation.is_valid() {
        let total = validation.model_errors.len()
            + validation.violations.len()
            + validation.unplaced.len();
        return Err(format!(
            "La oferta todavía no está completa ni válida ({total} incidencia(s)); resolvé las incidencias antes de exportar."
        ));
    }

    let policy = institution.session_policy();

    let mut records: Vec<(
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        u32,
        Weekday,
        String,
    )> = Vec::new();
    for assignment in workspace.plan.assignments() {
        let Some(group) = institution.group(&assignment.group_id) else {
            continue;
        };
        let Some(subject) = institution.subject(&group.subject_id) else {
            continue;
        };
        let Some(layout) = group.session_layout_with(&policy) else {
            continue;
        };
        let Some(periods) = layout.get(assignment.session_index).copied() else {
            continue;
        };
        let Some((_, end)) = resolve_session_span_bounds(
            &institution.calendar,
            &policy,
            assignment.weekday,
            assignment.start,
            periods,
        ) else {
            continue;
        };
        let teacher = institution
            .teacher(&assignment.teacher_id)
            .map(|teacher| teacher.name.clone())
            .unwrap_or_else(|| assignment.teacher_id.clone());
        let space = institution
            .space(&assignment.space_id)
            .map(|space| space.name.clone())
            .unwrap_or_else(|| assignment.space_id.clone());

        records.push((
            subject.id.clone(),
            subject.name.clone(),
            group.id.clone(),
            group.shift.clone(),
            teacher,
            weekday_label(assignment.weekday).to_string(),
            assignment.start.to_string(),
            end.to_string(),
            space,
            group.students,
            assignment.weekday,
            assignment.start.to_string(),
        ));
    }

    records.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.2.cmp(&right.2))
            .then_with(|| left.10.cmp(&right.10))
            .then_with(|| left.8.cmp(&right.8))
    });

    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet
        .set_name("Oferta")
        .map_err(|error| error.to_string())?;
    let bold = Format::new().set_bold();

    let headers = [
        "Código materia",
        "Materia",
        "Grupo",
        "Turno",
        "Docente",
        "Día",
        "Hora inicio",
        "Hora fin",
        "Aula",
        "Cupo",
    ];
    for (column, header) in headers.iter().enumerate() {
        sheet
            .write_string_with_format(0, column as u16, *header, &bold)
            .map_err(|error| error.to_string())?;
    }
    sheet
        .set_column_width(0, 16)
        .map_err(|error| error.to_string())?;
    sheet
        .set_column_width(1, 32)
        .map_err(|error| error.to_string())?;
    sheet
        .set_column_width(2, 14)
        .map_err(|error| error.to_string())?;
    sheet
        .set_column_width(3, 12)
        .map_err(|error| error.to_string())?;
    sheet
        .set_column_width(4, 34)
        .map_err(|error| error.to_string())?;
    sheet
        .set_column_width(5, 12)
        .map_err(|error| error.to_string())?;
    sheet
        .set_column_width(8, 24)
        .map_err(|error| error.to_string())?;

    for (index, record) in records.iter().enumerate() {
        let row = index as u32 + 1;
        let cells: [String; 10] = [
            record.0.clone(),
            record.1.clone(),
            record.2.clone(),
            record.3.clone(),
            record.4.clone(),
            record.5.clone(),
            record.6.clone(),
            record.7.clone(),
            record.8.clone(),
            record.9.to_string(),
        ];
        for (column, value) in cells.iter().enumerate() {
            sheet
                .write_string(row, column as u16, value)
                .map_err(|error| error.to_string())?;
        }
    }

    workbook.save_to_buffer().map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use calamine::{Data, Reader, open_workbook_auto_from_rs};

    use crate::workspace::ulsa_default_workspace;

    use super::offer_workbook;

    fn cell_text(cell: &Data) -> String {
        match cell {
            Data::String(value) => value.clone(),
            Data::Empty => String::new(),
            other => other.to_string(),
        }
    }

    #[test]
    fn exporta_las_sesiones_de_la_oferta_con_sus_columnas() {
        let workspace = ulsa_default_workspace();
        let bytes = offer_workbook(&workspace).unwrap();
        let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes)).unwrap();
        let range = workbook.worksheet_range("Oferta").unwrap();
        let rows: Vec<Vec<String>> = range
            .rows()
            .map(|row| row.iter().map(cell_text).collect())
            .collect();

        assert_eq!(rows.len(), 8);
        assert_eq!(
            rows[0],
            vec![
                "Código materia",
                "Materia",
                "Grupo",
                "Turno",
                "Docente",
                "Día",
                "Hora inicio",
                "Hora fin",
                "Aula",
                "Cupo",
            ]
        );
        assert_eq!(
            rows[1],
            vec![
                "dibujo-1",
                "Dibujo Técnico",
                "dibujo-1-G1",
                "Diurno",
                "Docente de Dibujo",
                "Jueves",
                "08:00",
                "09:40",
                "Taller de dibujo",
                "24",
            ]
        );
        assert_eq!(rows[8 - 1][0], "prog-1");
        assert_eq!(rows[8 - 1][2], "prog-1-G1");
        assert!(rows.iter().all(|row| row.len() == 10));
    }
}
