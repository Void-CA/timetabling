use std::collections::BTreeMap;

use crate::institution::model::Area;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::cell;
use super::super::issue::model_issue;
use super::super::options::ImportIssue;

pub(crate) fn apply_area(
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
