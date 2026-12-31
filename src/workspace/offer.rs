use rust_xlsxwriter::{Format, Workbook};

use crate::institution::display::weekday_label;
use crate::institution::validation::{Validator, resolve_session_span_bounds};
use crate::temporal::Weekday;
use crate::workspace::Workspace;

struct OfferRow {
    subject_id: String,
    subject_name: String,
    programs: String,
    year: u32,
    term: u32,
    group_id: String,
    shift: String,
    teacher: String,
    weekday: Weekday,
    start: String,
    end: String,
    space: String,
    students: u32,
}

/// Construye el libro XLSX con la oferta inscribible del período.
///
/// Una fila por sesión de cada grupo, con los datos que necesita el sistema de
/// inscripción. Solo se exporta una oferta completa y sin violaciones duras.
pub fn offer_workbook(workspace: &Workspace) -> Result<Vec<u8>, String> {
    let institution = &workspace.institution;
    let validation = Validator::validate_plan(institution, &workspace.plan);

    if !validation.is_valid() {
        let total =
            validation.model_errors.len() + validation.violations.len() + validation.unplaced.len();
        return Err(format!(
            "La oferta todavía no está completa ni válida ({total} incidencia(s)); resolvé las incidencias antes de exportar."
        ));
    }

    let policy = institution.session_policy();

    let mut records: Vec<OfferRow> = Vec::new();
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

        let programs = institution
            .programs_for(&group.subject_id, group.year)
            .into_iter()
            .map(|program| program.name.clone())
            .collect::<Vec<_>>()
            .join(", ");
        records.push(OfferRow {
            subject_id: subject.id.clone(),
            subject_name: subject.name.clone(),
            programs,
            year: group.year,
            term: institution.offer_term,
            group_id: group.id.clone(),
            shift: group.shift.clone(),
            teacher,
            weekday: assignment.weekday,
            start: assignment.start.to_string(),
            end: end.to_string(),
            space,
            students: group.students,
        });
    }

    records.sort_by(|left, right| {
        left.subject_id
            .cmp(&right.subject_id)
            .then_with(|| left.year.cmp(&right.year))
            .then_with(|| left.group_id.cmp(&right.group_id))
            .then_with(|| left.weekday.cmp(&right.weekday))
            .then_with(|| left.space.cmp(&right.space))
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
        "Carrera(s)",
        "Año",
        "Cuatrimestre",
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
    let widths: [(u16, f64); 13] = [
        (0, 16.0),
        (1, 32.0),
        (2, 34.0),
        (3, 8.0),
        (4, 13.0),
        (5, 18.0),
        (6, 12.0),
        (7, 34.0),
        (8, 12.0),
        (9, 12.0),
        (10, 12.0),
        (11, 24.0),
        (12, 8.0),
    ];
    for (column, width) in widths {
        sheet
            .set_column_width(column, width)
            .map_err(|error| error.to_string())?;
    }

    for (index, record) in records.iter().enumerate() {
        let row = index as u32 + 1;
        let cells: [String; 13] = [
            record.subject_id.clone(),
            record.subject_name.clone(),
            record.programs.clone(),
            record.year.to_string(),
            record.term.to_string(),
            record.group_id.clone(),
            record.shift.clone(),
            record.teacher.clone(),
            weekday_label(record.weekday).to_string(),
            record.start.clone(),
            record.end.clone(),
            record.space.clone(),
            record.students.to_string(),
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
                "Carrera(s)",
                "Año",
                "Cuatrimestre",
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
                "Ingeniería en Gestión Industrial",
                "1",
                "1",
                "dibujo-1-A1-G1",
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
        assert_eq!(rows[8 - 1][5], "prog-1-A1-G1");
        assert!(rows.iter().all(|row| row.len() == 13));
    }
}
