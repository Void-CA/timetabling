use timetabling::institution::{Demand, Group, Institution, ModelError, SpaceKind};
use timetabling::temporal::Weekday;

use super::support::{at, base_week};

#[test]
fn limites_del_modelo_rechazan_parametros_invalidos() {
    let unsupported_group =
        Group::new("bad", "mate", 1, "Diurno", 20, 0, None, SpaceKind::Aula).unwrap();
    let unsupported_errors = Institution::builder(base_week())
        .group(unsupported_group)
        .build()
        .unwrap_err();
    assert!(unsupported_errors.iter().any(|error| matches!(
        error,
        ModelError::UnsupportedWeeklyPeriods {
            weekly_periods: 0,
            ..
        }
    )));

    let zero_max = Institution::builder(base_week())
        .max_group_size(0)
        .build()
        .unwrap_err();
    assert!(zero_max.contains(&ModelError::InvalidMaxGroupSize));

    let result = Institution::builder(base_week())
        .demand(Demand::new("missing", 1, "Diurno", 0))
        .group(
            Group::new(
                "ghost",
                "missing",
                1,
                "Diurno",
                20,
                2,
                None,
                SpaceKind::Aula,
            )
            .unwrap(),
        )
        .build();
    let errors = result.unwrap_err();

    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownSubject { subject_id, .. } if subject_id == "missing"
    )));
    assert!(errors.iter().any(|error| matches!(
        error,
        ModelError::UnknownDemandSubject { subject_id } if subject_id == "missing"
    )));
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, ModelError::InvalidDemandStudents { .. }))
    );
    let _ = at(8, 0);
    let _ = Weekday::Monday;
}
