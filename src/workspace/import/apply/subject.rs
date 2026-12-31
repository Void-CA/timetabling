use std::collections::BTreeMap;

use crate::institution::model::Subject;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_list, parse_u32};
use super::super::issue::model_issue;
use super::super::options::ImportIssue;

pub(crate) fn apply_subject(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let weekly_periods = parse_u32(
        cell(columns, fields, "weekly_periods"),
        "weekly_periods",
    )?;
    let required_tags = parse_list(cell(columns, fields, "required_tags"));
    let subject = Subject::new(
        cell(columns, fields, "id"),
        cell(columns, fields, "name"),
        cell(columns, fields, "area_id"),
        weekly_periods,
        required_tags,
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
