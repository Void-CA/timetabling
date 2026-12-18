use std::collections::BTreeMap;

use crate::institution::model::{
    Area, Cohort, CurriculumEntry, Program, Space, StudyPlan, Subject, Teacher,
};
use crate::institution::validation::Validator;

use super::generation::{ChangeAction, ProjectedChange};
use super::model::Workspace;
use super::provenance::{
    ConfidenceLevel, DataSource, DataSourceKind, ProvenanceKey, ProvenanceRecord,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTarget {
    Areas,
    Subjects,
    Spaces,
    Teachers,
    Programs,
    StudyPlans,
    Curriculum,
    Cohorts,
}

impl ImportTarget {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "areas" => Ok(Self::Areas),
            "subjects" => Ok(Self::Subjects),
            "spaces" => Ok(Self::Spaces),
            "teachers" => Ok(Self::Teachers),
            "programs" => Ok(Self::Programs),
            "study_plans" | "studyplans" | "plans" => Ok(Self::StudyPlans),
            "curriculum" => Ok(Self::Curriculum),
            "cohorts" => Ok(Self::Cohorts),
            other => Err(format!(
                "destino de importación inválido: '{other}' (usá areas, subjects, spaces, teachers, programs, study_plans, curriculum o cohorts)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Areas => "areas",
            Self::Subjects => "subjects",
            Self::Spaces => "spaces",
            Self::Teachers => "teachers",
            Self::Programs => "programs",
            Self::StudyPlans => "study_plans",
            Self::Curriculum => "curriculum",
            Self::Cohorts => "cohorts",
        }
    }

    fn required_columns(self) -> &'static [&'static str] {
        match self {
            Self::Areas => &["id", "name"],
            Self::Subjects => &["id", "name", "area_id"],
            Self::Spaces => &["id", "name", "capacity", "tags"],
            Self::Teachers => &["id", "name", "areas", "max_weekly_periods"],
            Self::Programs => &["id", "name"],
            Self::StudyPlans => &["id", "program_id", "name", "levels"],
            Self::Curriculum => &[
                "study_plan_id",
                "level",
                "subject_id",
                "weekly_periods",
                "required_tags",
                "split_by_group",
            ],
            Self::Cohorts => &["id", "name", "study_plan_id", "level", "students"],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportIssue {
    pub row: Option<usize>,
    pub column: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOptions {
    pub target: ImportTarget,
    pub format: String,
    pub content: String,
    pub source_reference: Option<String>,
}

impl ImportOptions {
    pub fn new(
        target: ImportTarget,
        format: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            target,
            format: format.into(),
            content: content.into(),
            source_reference: None,
        }
    }

    pub fn with_source_reference(mut self, reference: impl Into<String>) -> Self {
        self.source_reference = Some(reference.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOutcome {
    pub target: ImportTarget,
    pub changes: Vec<ProjectedChange>,
    pub warnings: Vec<String>,
    pub errors: Vec<ImportIssue>,
    pub workspace: Workspace,
}

impl ImportOutcome {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Importa una tabla CSV/TSV en el workspace como operación de upsert.
///
/// No elimina entidades ausentes. Si hay errores de formato o del modelo no
/// aplica cambios y devuelve el workspace original junto con los errores.
pub fn import_table(workspace: &Workspace, options: &ImportOptions) -> ImportOutcome {
    let mut errors = Vec::new();
    let mut changes = Vec::new();
    let mut warnings = Vec::new();
    let mut candidate = workspace.clone();
    let record = import_record(options);

    let delimiter = detect_delimiter(&options.format, &options.content);
    let rows = match parse_rows(&options.content, delimiter) {
        Ok(rows) => rows,
        Err(issue) => {
            return ImportOutcome {
                target: options.target,
                changes,
                warnings,
                errors: vec![issue],
                workspace: workspace.clone(),
            };
        }
    };

    if rows.is_empty() {
        errors.push(ImportIssue {
            row: Some(1),
            column: None,
            message: "la tabla está vacía".to_string(),
        });
        return ImportOutcome {
            target: options.target,
            changes,
            warnings,
            errors,
            workspace: workspace.clone(),
        };
    }

    let (header_line, header_fields) = &rows[0];
    let mut columns = BTreeMap::new();

    for (index, header) in header_fields.iter().enumerate() {
        let normalized = header.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            continue;
        }
        if columns.insert(normalized.clone(), index).is_some() {
            errors.push(ImportIssue {
                row: Some(*header_line),
                column: Some(normalized),
                message: "columna duplicada en el encabezado".to_string(),
            });
        }
    }

    for required in options.target.required_columns() {
        if !columns.contains_key(*required) {
            errors.push(ImportIssue {
                row: Some(*header_line),
                column: Some((*required).to_string()),
                message: format!("falta la columna obligatoria '{required}'"),
            });
        }
    }

    if !errors.is_empty() {
        return ImportOutcome {
            target: options.target,
            changes,
            warnings,
            errors,
            workspace: workspace.clone(),
        };
    }

    let width = header_fields.len();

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

        let result = match options.target {
            ImportTarget::Areas => apply_area(&mut candidate, fields, &columns, &record),
            ImportTarget::Subjects => apply_subject(&mut candidate, fields, &columns, &record),
            ImportTarget::Spaces => apply_space(&mut candidate, fields, &columns, &record),
            ImportTarget::Teachers => apply_teacher(&mut candidate, fields, &columns, &record),
            ImportTarget::Programs => apply_program(&mut candidate, fields, &columns, &record),
            ImportTarget::StudyPlans => apply_study_plan(&mut candidate, fields, &columns, &record),
            ImportTarget::Curriculum => apply_curriculum(&mut candidate, fields, &columns, &record),
            ImportTarget::Cohorts => apply_cohort(&mut candidate, fields, &columns, &record),
        };

        match result {
            Ok(mut row_changes) => changes.append(&mut row_changes),
            Err(issue) => {
                let mut issue = issue;
                issue.row = Some(*line);
                errors.push(issue);
            }
        }
    }

    if errors.is_empty() {
        let model_errors = Validator::validate_model(&candidate.institution);
        for error in model_errors {
            errors.push(ImportIssue {
                row: None,
                column: None,
                message: error.to_string(),
            });
        }
    }

    if !errors.is_empty() {
        return ImportOutcome {
            target: options.target,
            changes,
            warnings,
            errors,
            workspace: workspace.clone(),
        };
    }

    if changes.is_empty() {
        warnings.push("No hay cambios: las filas ya coinciden con los datos actuales.".to_string());
    }

    ImportOutcome {
        target: options.target,
        changes,
        warnings,
        errors,
        workspace: candidate,
    }
}

fn apply_area(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let area = Area::new(cell(columns, fields, "id"), cell(columns, fields, "name"))
        .map_err(model_issue)?;
    let collection = &mut workspace.institution.areas;
    let position = collection.iter().position(|item| item.id == area.id);
    let mut changes = Vec::new();
    if let Some(index) = position {
        if collection[index] != area {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "area",
                id: area.id.clone(),
                detail: area.name.clone(),
            });
            collection[index] = area.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "area",
            id: area.id.clone(),
            detail: area.name.clone(),
        });
        collection.push(area.clone());
    }
    if !changes.is_empty() {
        workspace
            .provenance
            .insert(ProvenanceKey::entity("area", &area.id), record.clone());
    }
    Ok(changes)
}

fn apply_subject(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let subject = Subject::new(
        cell(columns, fields, "id"),
        cell(columns, fields, "name"),
        cell(columns, fields, "area_id"),
    )
    .map_err(model_issue)?;
    let collection = &mut workspace.institution.subjects;
    let position = collection.iter().position(|item| item.id == subject.id);
    let unchanged = position.is_some_and(|index| collection[index] == subject);
    let mut changes = Vec::new();
    if let Some(index) = position {
        if !unchanged {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "subject",
                id: subject.id.clone(),
                detail: format!("{}, área {}", subject.name, subject.area_id),
            });
            collection[index] = subject.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "subject",
            id: subject.id.clone(),
            detail: format!("{}, área {}", subject.name, subject.area_id),
        });
        collection.push(subject.clone());
    }
    if !changes.is_empty() {
        workspace.provenance.insert(
            ProvenanceKey::entity("subject", &subject.id),
            record.clone(),
        );
    }
    Ok(changes)
}

fn apply_space(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let id = cell(columns, fields, "id");
    let capacity = parse_u32(cell(columns, fields, "capacity"), "capacity")?;
    let tags = parse_list(cell(columns, fields, "tags"));
    let existing = workspace
        .institution
        .spaces
        .iter()
        .find(|space| space.id == id)
        .cloned();
    let availability = existing
        .as_ref()
        .and_then(|space| space.availability.clone());
    let space = Space::new(
        id,
        cell(columns, fields, "name"),
        capacity,
        tags,
        availability,
    )
    .map_err(model_issue)?;
    let changed = existing.as_ref() != Some(&space);
    let action = if existing.is_some() {
        ChangeAction::Update
    } else {
        ChangeAction::Create
    };

    if changed {
        if let Some(existing) = existing {
            let index = workspace
                .institution
                .spaces
                .iter()
                .position(|item| item.id == existing.id)
                .expect("el espacio existente está en la colección");
            workspace.institution.spaces[index] = space.clone();
        } else {
            workspace.institution.spaces.push(space.clone());
        }
        workspace
            .provenance
            .insert(ProvenanceKey::entity("space", &space.id), record.clone());
        Ok(vec![ProjectedChange {
            action,
            entity: "space",
            id: space.id,
            detail: format!("{} · capacidad {}", space.name, space.capacity),
        }])
    } else {
        Ok(Vec::new())
    }
}

fn apply_teacher(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let id = cell(columns, fields, "id");
    let areas = parse_list(cell(columns, fields, "areas"));
    let max_weekly_periods = parse_optional_u32(
        cell(columns, fields, "max_weekly_periods"),
        "max_weekly_periods",
    )?;
    let existing = workspace
        .institution
        .teachers
        .iter()
        .find(|teacher| teacher.id == id)
        .cloned();
    let availability = existing
        .as_ref()
        .and_then(|teacher| teacher.availability.clone());
    let teacher = Teacher::new(
        id,
        cell(columns, fields, "name"),
        areas,
        availability,
        max_weekly_periods,
    )
    .map_err(model_issue)?;
    let changed = existing.as_ref() != Some(&teacher);
    let action = if existing.is_some() {
        ChangeAction::Update
    } else {
        ChangeAction::Create
    };

    if changed {
        if let Some(existing) = existing {
            let index = workspace
                .institution
                .teachers
                .iter()
                .position(|item| item.id == existing.id)
                .expect("el docente existente está en la colección");
            workspace.institution.teachers[index] = teacher.clone();
        } else {
            workspace.institution.teachers.push(teacher.clone());
        }
        workspace.provenance.insert(
            ProvenanceKey::entity("teacher", &teacher.id),
            record.clone(),
        );
        Ok(vec![ProjectedChange {
            action,
            entity: "teacher",
            id: teacher.id,
            detail: teacher.name.clone(),
        }])
    } else {
        Ok(Vec::new())
    }
}

fn apply_program(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let program = Program::new(cell(columns, fields, "id"), cell(columns, fields, "name"))
        .map_err(model_issue)?;
    let collection = &mut workspace.institution.programs;
    let position = collection.iter().position(|item| item.id == program.id);
    let mut changes = Vec::new();
    if let Some(index) = position {
        if collection[index] != program {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "program",
                id: program.id.clone(),
                detail: program.name.clone(),
            });
            collection[index] = program.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "program",
            id: program.id.clone(),
            detail: program.name.clone(),
        });
        collection.push(program.clone());
    }
    if !changes.is_empty() {
        workspace.provenance.insert(
            ProvenanceKey::entity("program", &program.id),
            record.clone(),
        );
    }
    Ok(changes)
}

fn apply_study_plan(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let levels = parse_list(cell(columns, fields, "levels"));
    let plan = StudyPlan::new(
        cell(columns, fields, "id"),
        cell(columns, fields, "program_id"),
        cell(columns, fields, "name"),
        levels,
    )
    .map_err(model_issue)?;
    let collection = &mut workspace.institution.study_plans;
    let position = collection.iter().position(|item| item.id == plan.id);
    let mut changes = Vec::new();
    if let Some(index) = position {
        if collection[index] != plan {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "study_plan",
                id: plan.id.clone(),
                detail: format!("{} · {} niveles", plan.name, plan.level_count()),
            });
            collection[index] = plan.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "study_plan",
            id: plan.id.clone(),
            detail: format!("{} · {} niveles", plan.name, plan.level_count()),
        });
        collection.push(plan.clone());
    }
    if !changes.is_empty() {
        workspace.provenance.insert(
            ProvenanceKey::entity("study_plan", &plan.id),
            record.clone(),
        );
    }
    Ok(changes)
}

fn apply_curriculum(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let level = parse_u32(cell(columns, fields, "level"), "level")?;
    let weekly_periods = parse_u32(cell(columns, fields, "weekly_periods"), "weekly_periods")?;
    let split_by_group = parse_bool(cell(columns, fields, "split_by_group"), "split_by_group")?;
    let entry = CurriculumEntry::new(
        cell(columns, fields, "study_plan_id"),
        level,
        cell(columns, fields, "subject_id"),
        weekly_periods,
        parse_list(cell(columns, fields, "required_tags")),
        split_by_group,
    );
    let collection = &mut workspace.institution.curriculum;
    let position = collection.iter().position(|item| {
        item.study_plan_id == entry.study_plan_id
            && item.level == entry.level
            && item.subject_id == entry.subject_id
    });
    let mut changes = Vec::new();
    if let Some(index) = position {
        if collection[index] != entry {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "curriculum_entry",
                id: curriculum_key(&entry),
                detail: format!("{} períodos", entry.weekly_periods),
            });
            collection[index] = entry.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "curriculum_entry",
            id: curriculum_key(&entry),
            detail: format!("{} períodos", entry.weekly_periods),
        });
        collection.push(entry.clone());
    }
    if !changes.is_empty() {
        workspace.provenance.insert(
            ProvenanceKey::entity("curriculum_entry", &curriculum_key(&entry)),
            record.clone(),
        );
    }
    Ok(changes)
}

fn apply_cohort(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let id = cell(columns, fields, "id");
    let mut cohort = Cohort::new(id, cell(columns, fields, "name")).map_err(model_issue)?;
    let study_plan_id = cell(columns, fields, "study_plan_id");
    cohort.study_plan_id = (!study_plan_id.is_empty()).then(|| study_plan_id.to_string());
    cohort.level = parse_optional_u32(cell(columns, fields, "level"), "level")?;
    cohort.students = parse_optional_u32(cell(columns, fields, "students"), "students")?;

    let collection = &mut workspace.institution.cohorts;
    let position = collection.iter().position(|item| item.id == cohort.id);
    let mut changes = Vec::new();
    if let Some(index) = position {
        if collection[index] != cohort {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "cohort",
                id: cohort.id.clone(),
                detail: cohort_detail(&cohort),
            });
            collection[index] = cohort.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "cohort",
            id: cohort.id.clone(),
            detail: cohort_detail(&cohort),
        });
        collection.push(cohort.clone());
    }
    if !changes.is_empty() {
        workspace
            .provenance
            .insert(ProvenanceKey::entity("cohort", &cohort.id), record.clone());
    }
    Ok(changes)
}

fn cohort_detail(cohort: &Cohort) -> String {
    let students = cohort
        .students
        .map(|students| format!("{students} estudiantes"))
        .unwrap_or_else(|| "sin matrícula".to_string());
    format!("{students} · {}", cohort.name)
}

fn curriculum_key(entry: &CurriculumEntry) -> String {
    format!(
        "{}:{}:{}",
        entry.study_plan_id, entry.level, entry.subject_id
    )
}

fn import_record(options: &ImportOptions) -> ProvenanceRecord {
    let reference = options
        .source_reference
        .clone()
        .unwrap_or_else(|| format!("importación {}", options.target.as_str()));
    ProvenanceRecord {
        source: DataSource {
            kind: DataSourceKind::InstitutionalDocument,
            reference: Some(reference),
        },
        confidence: ConfidenceLevel::High,
        note: Some(format!(
            "Importado desde tabla '{}'.",
            options.target.as_str()
        )),
    }
}

fn model_issue(error: crate::institution::ModelError) -> ImportIssue {
    ImportIssue {
        row: None,
        column: None,
        message: error.to_string(),
    }
}

fn cell<'a>(columns: &BTreeMap<String, usize>, fields: &'a [String], column: &str) -> &'a str {
    columns
        .get(column)
        .and_then(|index| fields.get(*index))
        .map(String::as_str)
        .unwrap_or("")
        .trim()
}

fn parse_u32(value: &str, column: &str) -> Result<u32, ImportIssue> {
    value.parse::<u32>().map_err(|_| ImportIssue {
        row: None,
        column: Some(column.to_string()),
        message: format!("valor entero inválido: '{value}'"),
    })
}

fn parse_optional_u32(value: &str, column: &str) -> Result<Option<u32>, ImportIssue> {
    if value.trim().is_empty() {
        Ok(None)
    } else {
        parse_u32(value, column).map(Some)
    }
}

fn parse_bool(value: &str, column: &str) -> Result<bool, ImportIssue> {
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

fn parse_list(value: &str) -> Vec<String> {
    value
        .split(['|', ';'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

fn detect_delimiter(format: &str, content: &str) -> char {
    match format.trim().to_ascii_lowercase().as_str() {
        "tsv" | "tab" => '\t',
        "csv" => ',',
        _ => content
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|line| if line.contains('\t') { '\t' } else { ',' })
            .unwrap_or(','),
    }
}

fn parse_rows(content: &str, delimiter: char) -> Result<Vec<(usize, Vec<String>)>, ImportIssue> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_csv_con_comillas_y_tsv_con_tabs() {
        let rows = parse_rows("id,name\n\"a,1\",\"Mate \"\"I\"\"\"\n", ',').unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].1[0], "a,1");
        assert_eq!(rows[1].1[1], "Mate \"I\"");

        let tsv = parse_rows("id\tname\na\tAula 1\n", '\t').unwrap();
        assert_eq!(tsv.len(), 2);
        assert_eq!(tsv[1].1[1], "Aula 1");
    }
}
