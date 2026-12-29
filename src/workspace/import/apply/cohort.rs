use std::collections::BTreeMap;

use crate::institution::model::Cohort;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_optional_u32};
use super::super::issue::model_issue;
use super::super::options::ImportIssue;

pub(crate) fn apply_cohort(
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

pub(crate) fn cohort_detail(cohort: &Cohort) -> String {
    let students = cohort
        .students
        .map(|students| format!("{students} estudiantes"))
        .unwrap_or_else(|| "sin matrícula".to_string());
    format!("{students} · {}", cohort.name)
}
