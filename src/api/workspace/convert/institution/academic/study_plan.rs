use crate::api::error::ApiError;
use crate::institution::model::StudyPlan;

use super::super::error::model_error_to_api;
use crate::api::workspace::dto::StudyPlanDto;

pub(crate) fn study_plan_from_dto(dto: StudyPlanDto) -> Result<StudyPlan, ApiError> {
    StudyPlan::new(dto.id, dto.program_id, dto.name, dto.levels).map_err(model_error_to_api)
}

pub(crate) fn study_plan_to_dto(plan: &StudyPlan) -> StudyPlanDto {
    StudyPlanDto {
        id: plan.id.clone(),
        program_id: plan.program_id.clone(),
        name: plan.name.clone(),
        levels: plan.levels.clone(),
    }
}
