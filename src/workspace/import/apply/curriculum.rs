use std::collections::BTreeMap;

use crate::institution::model::CurriculumEntry;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_list, parse_u32};
use super::super::options::ImportIssue;

pub(crate) fn apply_curriculum_entry(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let year = parse_u32(cell(columns, fields, "year"), "year")?;
    let term = parse_u32(cell(columns, fields, "term"), "term")?;
    let entry = CurriculumEntry::new(
        cell(columns, fields, "program_id"),
        cell(columns, fields, "subject_id"),
        year,
        term,
        parse_list(cell(columns, fields, "prerequisites")),
    );
    let key = format!("{}:{}", entry.program_id, entry.subject_id);
    let collection = &mut workspace.institution.curriculum;
    let position = collection.iter().position(|item| {
        item.program_id == entry.program_id && item.subject_id == entry.subject_id
    });
    let mut changes = Vec::new();

    if let Some(index) = position {
        if collection[index] != entry {
            changes.push(ProjectedChange {
                action: ChangeAction::Update,
                entity: "curriculum",
                id: key.clone(),
                detail: format!(
                    "{} en {} (año {} · cuatrimestre {})",
                    entry.subject_id, entry.program_id, entry.year, entry.term
                ),
            });
            collection[index] = entry.clone();
        }
    } else {
        changes.push(ProjectedChange {
            action: ChangeAction::Create,
            entity: "curriculum",
            id: key.clone(),
            detail: format!(
                "{} en {} (año {} · cuatrimestre {})",
                entry.subject_id, entry.program_id, entry.year, entry.term
            ),
        });
        collection.push(entry);
    }

    if !changes.is_empty() {
        workspace
            .provenance
            .insert(ProvenanceKey::entity("curriculum", &key), record.clone());
    }
    Ok(changes)
}
