use super::*;
use crate::institution::ModelError;

#[test]
fn reporta_errores_de_integridad_del_modelo() {
    let mut institution = base_institution();
    institution.sections[0].subject_id = "nope".into();
    institution.sections[0].weekly_periods = 7;
    institution.spaces[0].capacity = 0;

    let report = Validator::validate(&institution, &valid_plan());

    assert!(!report.is_valid());
    assert!(report.violations.is_empty());
    assert!(report.unplaced.is_empty());
    assert!(report.model_errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownSubject { subject_id, .. } if subject_id == "nope"
    )));
    assert!(report.model_errors.iter().any(|error| matches!(
        error,
        ModelError::UnsupportedWeeklyPeriods {
            weekly_periods: 7,
            ..
        }
    )));
    assert!(report.model_errors.iter().any(|error| matches!(
        error,
        ModelError::ZeroSpaceCapacity { space_id } if space_id == "a101"
    )));
}

#[test]
fn builder_valida_los_parametros_del_modelo() {
    let result = Institution::builder(calendar())
        .section(
            Section::new(
                "ghost",
                "nope",
                vec!["missing-group".into()],
                0,
                2,
                None,
                set(&[]),
            )
            .unwrap(),
        )
        .build();

    let errors = result.unwrap_err();

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownSubject { subject_id, .. } if subject_id == "nope"
    )));
    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownStudentGroup { group_id, .. } if group_id == "missing-group"
    )));
}
