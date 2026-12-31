use std::collections::BTreeMap;

use crate::institution::model::Program;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_u32};
use super::super::issue::model_issue;
use super::super::options::ImportIssue;

pub(crate) fn apply_program(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let term_count = parse_u32(cell(columns, fields, "term_count"), "term_count")?;
    let program = Program::new(
        cell(columns, fields, "id"),
        cell(columns, fields, "name"),
        cell(columns, fields, "plan_name"),
        cell(columns, fields, "term_label"),
        term_count,
    )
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
                detail: format!("{} · {}", program.name, program.plan_name),
            });
            collection[index] = program.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "program",
            id: program.id.clone(),
            detail: format!("{} · {}", program.name, program.plan_name),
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
