use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::Institution;
use crate::institution::model::PROGRAM_YEARS;

pub(super) fn validate_demands(institution: &Institution, errors: &mut Vec<ModelError>) {
    let subject_ids: BTreeSet<&str> = institution
        .subjects
        .iter()
        .map(|subject| subject.id.as_str())
        .collect();
    let mut seen = BTreeSet::new();

    for demand in &institution.demands {
        if !subject_ids.contains(demand.subject_id.as_str()) {
            errors.push(ModelError::UnknownDemandSubject {
                subject_id: demand.subject_id.clone(),
            });
        }

        if demand.shift.trim().is_empty() {
            errors.push(ModelError::EmptyDemandShift {
                subject_id: demand.subject_id.clone(),
            });
        }

        if demand.year == 0 || demand.year > PROGRAM_YEARS {
            errors.push(ModelError::InvalidDemandYear {
                subject_id: demand.subject_id.clone(),
                year: demand.year,
                shift: demand.shift.clone(),
            });
        }

        if demand.students == 0 {
            errors.push(ModelError::InvalidDemandStudents {
                subject_id: demand.subject_id.clone(),
                shift: demand.shift.clone(),
            });
        }

        if !seen.insert((
            demand.subject_id.as_str(),
            demand.year,
            demand.shift.as_str(),
        )) {
            errors.push(ModelError::DuplicateDemand {
                subject_id: demand.subject_id.clone(),
                year: demand.year,
                shift: demand.shift.clone(),
            });
        }
    }
}
