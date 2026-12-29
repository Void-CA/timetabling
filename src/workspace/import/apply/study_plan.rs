use std::collections::BTreeMap;

use crate::institution::model::StudyPlan;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_list};
use super::super::issue::model_issue;
use super::super::options::ImportIssue;

pub(crate) fn apply_study_plan(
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
