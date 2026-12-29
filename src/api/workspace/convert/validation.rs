use crate::institution::validation::ValidationReport;

use crate::api::workspace::dto::{UnplacedSessionResponse, ValidationResponse};

pub(crate) fn validation_to_dto(report: &ValidationReport) -> ValidationResponse {
    ValidationResponse {
        valid: report.is_valid(),
        model_errors: report
            .model_errors
            .iter()
            .map(ToString::to_string)
            .collect(),
        violations: report.violations.iter().map(ToString::to_string).collect(),
        unplaced: report
            .unplaced
            .iter()
            .map(|unplaced| UnplacedSessionResponse {
                section_id: unplaced.section_id.clone(),
                session_index: unplaced.session_index,
                periods: unplaced.periods,
            })
            .collect(),
    }
}
