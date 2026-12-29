use std::collections::BTreeMap;

use crate::institution::model::CurriculumEntry;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_bool, parse_list, parse_u32};
use super::super::options::ImportIssue;

pub(crate) fn apply_curriculum(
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

pub(crate) fn curriculum_key(entry: &CurriculumEntry) -> String {
    format!(
        "{}:{}:{}",
        entry.study_plan_id, entry.level, entry.subject_id
    )
}
