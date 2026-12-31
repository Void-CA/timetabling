use crate::api::error::ApiError;
use crate::institution::model::Program;

use super::super::error::model_error_to_api;
use crate::api::workspace::dto::ProgramDto;

pub(crate) fn program_from_dto(dto: ProgramDto) -> Result<Program, ApiError> {
    Program::new(
        dto.id,
        dto.name,
        dto.plan_name,
        dto.term_label,
        dto.term_count,
    )
    .map_err(model_error_to_api)
}

pub(crate) fn program_to_dto(program: &Program) -> ProgramDto {
    ProgramDto {
        id: program.id.clone(),
        name: program.name.clone(),
        plan_name: program.plan_name.clone(),
        term_label: program.term_label.clone(),
        term_count: program.term_count,
    }
}
