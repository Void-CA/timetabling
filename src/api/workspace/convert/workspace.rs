use crate::institution::evaluation::evaluate_plan;
use crate::institution::validation::Validator;
use crate::workspace::WorkspaceRecord;

use super::{
    evaluation_to_dto, institution_to_dto, plan_to_dto, provenance_to_dto, schedule_to_dto,
    spatial_layout_to_dto, temporal_results_to_dto, validation_to_dto,
};
use crate::api::workspace::dto::{WorkspaceParametersDto, WorkspaceResponse, WorkspaceResultsDto};

pub(crate) fn workspace_response(
    record: &WorkspaceRecord,
    storage: &'static str,
) -> WorkspaceResponse {
    let workspace = &record.workspace;
    let validation = Validator::validate_plan(&workspace.institution, &workspace.plan);
    let evaluation = evaluate_plan(&workspace.institution, &workspace.plan);

    WorkspaceResponse {
        id: workspace.id.clone(),
        name: workspace.name.clone(),
        storage: storage.to_string(),
        revision: record.revision,
        provenance: provenance_to_dto(&workspace.provenance),
        parameters: WorkspaceParametersDto {
            institution: institution_to_dto(&workspace.institution),
            plan: plan_to_dto(&workspace.plan),
            spatial_layout: Some(spatial_layout_to_dto(&workspace.spatial_layout)),
        },
        results: WorkspaceResultsDto {
            temporal: temporal_results_to_dto(workspace),
            validation: validation_to_dto(&validation),
            schedule: schedule_to_dto(workspace),
            evaluation: evaluation_to_dto(&evaluation),
        },
    }
}
