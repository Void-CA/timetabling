use std::collections::BTreeMap;

use crate::workspace::generation::{ChangeAction, ProjectedChange};
use crate::workspace::model::Workspace;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord};

use super::super::cells::{cell, parse_u32};
use super::super::options::ImportIssue;

pub(crate) fn apply_enrollment(
    workspace: &mut Workspace,
    fields: &[String],
    columns: &BTreeMap<String, usize>,
    record: &ProvenanceRecord,
) -> Result<Vec<ProjectedChange>, ImportIssue> {
    let group_id = cell(columns, fields, "group_id").to_string();
    let enrolled = parse_u32(
        cell(columns, fields, "enrolled_students"),
        "enrolled_students",
    )?;

    let Some(group) = workspace
        .institution
        .groups
        .iter_mut()
        .find(|group| group.id == group_id)
    else {
        return Err(ImportIssue {
            row: None,
            column: Some("group_id".to_string()),
            message: format!("grupo desconocido: '{group_id}'"),
        });
    };

    if group.enrolled_students == Some(enrolled) {
        return Ok(Vec::new());
    }

    group.enrolled_students = Some(enrolled);
    workspace.provenance.insert(
        ProvenanceKey::entity("group", &group_id),
        record.clone(),
    );
    Ok(vec![ProjectedChange {
        action: ChangeAction::Update,
        entity: "group",
        id: group_id,
        detail: format!("inscriptos reales: {enrolled}"),
    }])
}
