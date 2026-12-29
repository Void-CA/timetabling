use std::collections::BTreeMap;

use crate::institution::model::Teacher;
use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_list, parse_optional_u32};
use super::super::issue::model_issue;
use super::super::options::ImportIssue;

pub(crate) fn apply_teacher(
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
