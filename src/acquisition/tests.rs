use std::io::Cursor;

use calamine::{Reader, open_workbook_auto_from_rs};
use rust_xlsxwriter::Workbook;

use crate::acquisition::{DatasetInput, run_dataset_import, template_for};
use crate::institution::model::{AvailabilityWindow, Teacher};
use crate::temporal::{DTime, Weekday};
use crate::workspace::{ChangeAction, ProvenanceKey, blank_workspace};

fn input<'a>(
    bytes: &'a [u8],
    file_name: Option<&'a str>,
    reference: Option<&'a str>,
) -> DatasetInput<'a> {
    DatasetInput {
        bytes,
        file_name,
        source_reference: reference,
    }
}

fn xlsx(sheets: &[(&str, &[&[&str]])]) -> Vec<u8> {
    let mut workbook = Workbook::new();
    for (name, rows) in sheets {
        {
            let worksheet = workbook.add_worksheet();
            worksheet.set_name(*name).unwrap();
            for (row_index, row) in rows.iter().enumerate() {
                for (column_index, value) in row.iter().enumerate() {
                    worksheet
                        .write_string(row_index as u32, column_index as u16, *value)
                        .unwrap();
                }
            }
        }
    }
    workbook.save_to_buffer().unwrap()
}

#[test]
fn genera_plantilla_xlsx_con_hojas_y_encabezados() {
    let bytes = template_for("teachers").unwrap();
    assert!(bytes.starts_with(b"PK\x03\x04"));
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes)).unwrap();
    let names = workbook.sheet_names();
    assert_eq!(names, vec!["Datos", "Ejemplo", "Instrucciones"]);

    let range = workbook.worksheet_range("Datos").unwrap();
    let headers: Vec<String> = range
        .rows()
        .next()
        .unwrap()
        .iter()
        .map(|cell| cell.to_string())
        .collect();
    assert_eq!(
        headers,
        vec![
            "Código",
            "Nombre",
            "Áreas habilitadas",
            "Carga máxima semanal (períodos)"
        ]
    );
}

#[test]
fn docentes_crea_areas_faltantes_y_conserva_disponibilidad() {
    let workspace = blank_workspace();
    let csv = "Código,Nombre,Áreas habilitadas,Carga máxima semanal (períodos)\nDOC-1,Ana Pérez,Matemática; Computación,20\n";

    let preview = run_dataset_import(
        &workspace,
        "teachers",
        input(
            csv.as_bytes(),
            Some("docentes.csv"),
            Some("secretaría 2027"),
        ),
    )
    .unwrap();
    assert!(preview.errors.is_empty(), "{:?}", preview.errors);
    assert_eq!(
        preview
            .changes
            .iter()
            .filter(|change| change.entity == "area" && change.action == ChangeAction::Create)
            .count(),
        2
    );
    assert!(
        preview
            .changes
            .iter()
            .any(|change| change.entity == "teacher")
    );
    assert_eq!(workspace.institution.teachers.len(), 0);
    assert_eq!(workspace.institution.areas.len(), 0);

    let imported = preview.workspace;
    let teacher = imported.institution.teacher("DOC-1").unwrap();
    assert_eq!(teacher.name, "Ana Pérez");
    assert_eq!(teacher.max_weekly_periods, Some(20));
    assert_eq!(
        teacher.areas,
        ["matematica", "computacion"]
            .into_iter()
            .map(String::from)
            .collect()
    );
    assert_eq!(
        imported.institution.area("matematica").unwrap().name,
        "Matemática"
    );
    let provenance = imported
        .provenance
        .get(&ProvenanceKey::entity("teacher", "DOC-1"))
        .unwrap();
    assert_eq!(
        provenance.source.reference.as_deref(),
        Some("secretaría 2027 · docentes.csv")
    );
    assert!(provenance.note.as_deref().unwrap().contains("fila 2"));
    let area_provenance = imported
        .provenance
        .get(&ProvenanceKey::entity("area", "computacion"))
        .unwrap();
    assert!(area_provenance.note.as_deref().unwrap().contains("fila 2"));

    // Actualización: conserva disponibilidad y reutiliza áreas existentes.
    let mut with_availability = imported.clone();
    let availability = vec![
        AvailabilityWindow::new(
            Weekday::Monday,
            DTime::new(8, 0, 0).unwrap(),
            DTime::new(12, 0, 0).unwrap(),
        )
        .unwrap(),
    ];
    with_availability.institution.teachers[0] = Teacher::new(
        "DOC-1",
        "Ana Pérez",
        ["matematica", "computacion"],
        Some(availability.clone()),
        Some(20),
    )
    .unwrap();

    let update_csv = "Código,Nombre,Áreas habilitadas,Carga máxima semanal (períodos)\nDOC-1,Ana Pérez Ruiz,matemática,\n";
    let update = run_dataset_import(
        &with_availability,
        "teachers",
        input(update_csv.as_bytes(), Some("docentes.csv"), None),
    )
    .unwrap();
    assert!(update.errors.is_empty(), "{:?}", update.errors);
    assert_eq!(update.changes.len(), 1);
    assert_eq!(update.changes[0].action, ChangeAction::Update);
    assert_eq!(
        update
            .changes
            .iter()
            .filter(|change| change.entity == "area")
            .count(),
        0
    );
    let updated = update.workspace.institution.teacher("DOC-1").unwrap();
    assert_eq!(updated.name, "Ana Pérez Ruiz");
    assert_eq!(updated.availability, Some(availability));
    assert_eq!(updated.max_weekly_periods, None);
    assert_eq!(
        updated.areas,
        ["matematica"].into_iter().map(String::from).collect()
    );
}

#[test]
fn importa_xlsx_y_elige_hoja_datos() {
    let workspace = blank_workspace();
    let bytes = xlsx(&[
        (
            "Ejemplo",
            &[
                &["Código", "Nombre", "Áreas habilitadas"],
                &["EJ", "No debe importarse", "Matemática"],
            ],
        ),
        (
            "Datos",
            &[
                &[
                    "Código",
                    "Nombre",
                    "Áreas habilitadas",
                    "Carga máxima semanal",
                ],
                &["DOC-9", "Beto Ruiz", "Física", "12"],
            ],
        ),
    ]);

    let outcome = run_dataset_import(
        &workspace,
        "teachers",
        input(&bytes, Some("docentes.xlsx"), None),
    )
    .unwrap();
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
    assert!(outcome.workspace.institution.teacher("DOC-9").is_some());
    assert!(outcome.workspace.institution.teacher("EJ").is_none());
    assert_eq!(
        outcome
            .workspace
            .institution
            .teacher("DOC-9")
            .unwrap()
            .max_weekly_periods,
        Some(12)
    );
    let provenance = outcome
        .workspace
        .provenance
        .get(&ProvenanceKey::entity("teacher", "DOC-9"))
        .unwrap();
    assert_eq!(
        provenance.source.reference.as_deref(),
        Some("docentes.xlsx")
    );
    assert!(
        provenance
            .note
            .as_deref()
            .unwrap()
            .contains("hoja «Datos», fila 2")
    );
}

#[test]
fn espacios_valida_tipo_y_capacidad() {
    let workspace = blank_workspace();
    let csv = "Código,Nombre,Capacidad,Tipo,Observaciones\nA101,Aula 101,40,Aula,ignorar\nLAB-01,Lab de cómputo,35,Salón de Cómputo,\n";

    let outcome = run_dataset_import(
        &workspace,
        "spaces",
        input(csv.as_bytes(), Some("espacios.csv"), None),
    )
    .unwrap();
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
    assert_eq!(outcome.changes.len(), 2);
    assert!(
        outcome
            .warnings
            .iter()
            .any(|warning| warning.contains("«Observaciones»"))
    );

    let a101 = outcome.workspace.institution.space("A101").unwrap();
    assert_eq!(a101.capacity, 40);
    assert_eq!(a101.kind, crate::institution::model::SpaceKind::Aula);
    let lab = outcome.workspace.institution.space("LAB-01").unwrap();
    assert_eq!(lab.kind, crate::institution::model::SpaceKind::SalonComputo);

    let invalid = "Código,Nombre,Capacidad,Tipo\nA101,Aula 101,0,Aula\n,Bloque sin código,20,Aula\nA101,Repetida,20,Aula\nB2,Bloque,cuarenta,Aula\n";
    let failed = run_dataset_import(
        &workspace,
        "spaces",
        input(invalid.as_bytes(), Some("espacios.csv"), None),
    )
    .unwrap();
    assert!(!failed.errors.is_empty());
    assert_eq!(failed.changes.len(), 0);
    assert_eq!(failed.workspace, workspace);
    assert!(failed.errors.iter().any(|issue| {
        issue.row == Some(2)
            && issue.column.as_deref() == Some("Capacidad")
            && issue.message.contains("mayor que 0")
    }));
    assert!(failed.errors.iter().any(|issue| {
        issue.row == Some(3)
            && issue.column.as_deref() == Some("Código")
            && issue.message.contains("Falta completar")
    }));
    assert!(failed.errors.iter().any(|issue| {
        issue.row == Some(4)
            && issue.column.as_deref() == Some("Código")
            && issue.message.contains("repetido")
    }));
    assert!(failed.errors.iter().any(|issue| {
        issue.row == Some(5)
            && issue.column.as_deref() == Some("Capacidad")
            && issue.message.contains("número entero")
    }));

    let bad_kind = "Código,Nombre,Capacidad,Tipo\nA1,Aula 1,20,Aula mágica\n";
    let failed = run_dataset_import(
        &workspace,
        "spaces",
        input(bad_kind.as_bytes(), Some("espacios.csv"), None),
    )
    .unwrap();
    assert!(failed.errors.iter().any(|issue| {
        issue.row == Some(2)
            && issue.column.as_deref() == Some("Tipo")
            && issue.message.contains("tipo de espacio inválido")
    }));
    assert_eq!(failed.changes.len(), 0);
}

#[test]
fn malla_curricular_crea_carrera_materias_compartidas_y_prerrequisitos() {
    let workspace = blank_workspace();
    let csv = "\
Carrera,Plan,Tipo de período,Período,Código materia,Nombre,Área,Períodos semanales,Tipo de espacio,Prerrequisitos
Ingeniería Electromecánica,2026,Cuatrimestre,1,mate-1,Matemática I,Matemática,4,Aula,
Ingeniería Electromecánica,2026,Cuatrimestre,2,mate-2,Matemática II,Matemática,4,Aula,mate-1
Ingeniería Electromecánica,2026,Cuatrimestre,2,fis-1,Física I,Física,4,Aula,mate-1
Licenciatura en Administración,2024,Semestre,1,mate-1,Matemática I,Matemática,4,Aula,
";
    let outcome = run_dataset_import(
        &workspace,
        "curriculum",
        input(
            csv.as_bytes(),
            Some("malla.csv"),
            Some("secretaría académica"),
        ),
    )
    .unwrap();
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);

    let institution = &outcome.workspace.institution;
    assert_eq!(institution.programs.len(), 2);
    let ime = institution.program("ingenieria-electromecanica").unwrap();
    assert_eq!(ime.name, "Ingeniería Electromecánica");
    assert_eq!(ime.plan_name, "2026");
    assert_eq!(ime.term_label, "Cuatrimestre");
    assert_eq!(ime.term_count, 2);
    let la = institution
        .program("licenciatura-en-administracion")
        .unwrap();
    assert_eq!(la.term_label, "Semestre");
    assert_eq!(la.term_count, 1);

    assert_eq!(institution.subjects.len(), 3);
    assert_eq!(institution.areas.len(), 2);
    assert_eq!(institution.curriculum.len(), 4);
    let mate_2 = institution
        .curriculum_entry("ingenieria-electromecanica", "mate-2")
        .unwrap();
    assert_eq!(mate_2.level, 2);
    assert_eq!(mate_2.prerequisites, vec!["mate-1".to_string()]);
    let shared = institution
        .curriculum_entry("licenciatura-en-administracion", "mate-1")
        .unwrap();
    assert_eq!(shared.level, 1);

    assert!(
        outcome
            .changes
            .iter()
            .any(|change| change.entity == "program")
    );
    assert!(
        outcome
            .changes
            .iter()
            .any(|change| change.entity == "curriculum")
    );
    assert!(
        outcome
            .changes
            .iter()
            .any(|change| change.entity == "subject" && change.id == "mate-1")
    );
    assert!(outcome.changes.iter().any(|change| change.entity == "area"));
    let provenance = outcome
        .workspace
        .provenance
        .get(&ProvenanceKey::entity(
            "curriculum",
            "ingenieria-electromecanica:mate-2",
        ))
        .unwrap();
    assert_eq!(
        provenance.source.reference.as_deref(),
        Some("secretaría académica · malla.csv")
    );
}

#[test]
fn malla_curricular_rechaza_ciclos_y_prerrequisitos_invalidos() {
    let workspace = blank_workspace();
    let cyclic = "\
Carrera,Plan,Tipo de período,Período,Código materia,Nombre,Área,Períodos semanales,Tipo de espacio,Prerrequisitos
Carrera X,2026,Cuatrimestre,1,a,Materia A,Área A,4,Aula,b
Carrera X,2026,Cuatrimestre,2,b,Materia B,Área A,4,Aula,a
";
    let outcome = run_dataset_import(
        &workspace,
        "curriculum",
        input(cyclic.as_bytes(), Some("malla.csv"), None),
    )
    .unwrap();
    assert_eq!(outcome.workspace, workspace);
    assert_eq!(outcome.changes.len(), 0);
    assert!(
        outcome
            .errors
            .iter()
            .any(|issue| issue.message.contains("ciclo") && issue.message.contains("a → b → a"))
    );

    let unknown = "\
Carrera,Plan,Tipo de período,Período,Código materia,Nombre,Área,Períodos semanales,Tipo de espacio,Prerrequisitos
Carrera X,2026,Cuatrimestre,1,a,Materia A,Área A,4,Aula,ghost
";
    let outcome = run_dataset_import(
        &workspace,
        "curriculum",
        input(unknown.as_bytes(), Some("malla.csv"), None),
    )
    .unwrap();
    assert_eq!(outcome.workspace, workspace);
    assert!(outcome.errors.iter().any(|issue| {
        issue.row == Some(2)
            && issue.column.as_deref() == Some("Prerrequisitos")
            && issue.message.contains("ghost")
    }));
}

#[test]
fn diagnostica_columnas_y_valores_invalidos() {
    let workspace = blank_workspace();
    let missing_column = "Código,Áreas habilitadas\nDOC-1,Matemática\n";
    let outcome = run_dataset_import(
        &workspace,
        "teachers",
        input(missing_column.as_bytes(), Some("docentes.csv"), None),
    )
    .unwrap();
    assert!(!outcome.errors.is_empty());
    assert!(outcome.errors.iter().any(|issue| {
        issue.row == Some(1)
            && issue.column.as_deref() == Some("Nombre")
            && issue.message.contains("columna obligatoria")
    }));
    assert_eq!(outcome.workspace, workspace);

    let invalid = "Código,Nombre,Áreas habilitadas,Carga máxima semanal (períodos)\nDOC-1,Ana,Matemática,abc\nDOC-2,,Matemática,\n";
    let outcome = run_dataset_import(
        &workspace,
        "teachers",
        input(invalid.as_bytes(), Some("docentes.csv"), None),
    )
    .unwrap();
    assert!(outcome.errors.iter().any(|issue| {
        issue.row == Some(2)
            && issue.column.as_deref() == Some("Carga máxima semanal (períodos)")
            && issue.message.contains("número entero")
    }));
    assert!(outcome.errors.iter().any(|issue| {
        issue.row == Some(3)
            && issue.column.as_deref() == Some("Nombre")
            && issue.message.contains("Falta completar")
    }));
    assert_eq!(outcome.workspace, workspace);

    let no_rows = "Código,Nombre,Áreas habilitadas\n";
    let empty = run_dataset_import(
        &workspace,
        "teachers",
        input(no_rows.as_bytes(), Some("docentes.csv"), None),
    )
    .unwrap();
    assert!(empty.errors.is_empty());
    assert!(empty.changes.is_empty());
    assert!(
        empty
            .warnings
            .iter()
            .any(|warning| warning.contains("filas de datos"))
    );
}
