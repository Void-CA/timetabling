use std::collections::BTreeMap;

use crate::institution::model::Space;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_space_kind, parse_u32};
use super::super::issue::model_issue;
use super::super::options::ImportIssue;

pub(crate) fn apply_space(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let id = cell(columns, fields, "id");
    let capacity = parse_u32(cell(columns, fields, "capacity"), "capacity")?;
    let kind = parse_space_kind(cell(columns, fields, "kind"), "kind")?;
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
        kind,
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
