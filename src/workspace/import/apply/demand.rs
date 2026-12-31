use std::collections::BTreeMap;

use crate::institution::model::Demand;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_u32};
use super::super::options::ImportIssue;

pub(crate) fn apply_demand(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let year = parse_u32(cell(columns, fields, "year"), "year")?;
    let students = parse_u32(cell(columns, fields, "students"), "students")?;
    let demand = Demand::new(
        cell(columns, fields, "subject_id"),
        year,
        cell(columns, fields, "shift"),
        students,
    );
    let key = format!("{}:{}:{}", demand.subject_id, demand.year, demand.shift);
    let collection = &mut workspace.institution.demands;
    let position = collection.iter().position(|item| {
        item.subject_id == demand.subject_id
            && item.year == demand.year
            && item.shift == demand.shift
    });
    let mut changes = Vec::new();
    if let Some(index) = position {
        if collection[index] != demand {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "demand",
                id: key.clone(),
                detail: format!(
                    "{} estudiantes · año {} · turno '{}'",
                    demand.students, demand.year, demand.shift
                ),
            });
            collection[index] = demand.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "demand",
            id: key.clone(),
            detail: format!(
                "{} estudiantes · año {} · turno '{}'",
                demand.students, demand.year, demand.shift
            ),
        });
        collection.push(demand.clone());
    }
    if !changes.is_empty() {
        workspace
            .provenance
            .insert(ProvenanceKey::entity("demand", &key), record.clone());
    }
    Ok(changes)
}
