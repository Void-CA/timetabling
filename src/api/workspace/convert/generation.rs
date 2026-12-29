use crate::workspace::{ChangeAction, GenerationPreview, ProjectedChange};

use crate::api::workspace::dto::{GenerationPreviewResponse, ProjectedChangeResponse};

pub(crate) fn projected_change_to_dto(change: &ProjectedChange) -> ProjectedChangeResponse {
    let action = match change.action {
        ChangeAction::Create => "create",
        ChangeAction::Update => "update",
        ChangeAction::Remove => "remove",
    };

    ProjectedChangeResponse {
        action: action.to_string(),
        entity: change.entity.to_string(),
        id: change.id.clone(),
        detail: change.detail.clone(),
    }
}

pub(crate) fn preview_to_dto(preview: &GenerationPreview) -> GenerationPreviewResponse {
    GenerationPreviewResponse {
        changes: preview
            .changes
            .iter()
            .map(projected_change_to_dto)
            .collect(),
        warnings: preview.warnings.clone(),
    }
}
