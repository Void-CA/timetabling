use timetabling::institution::{Institution, ModelError, Section};

use super::support::{base_week, tags};

#[test]
fn limites_del_modelo_rechazan_parametros_invalidos() {
    let empty_enrollment =
        Section::new("bad", "mate", Vec::new(), 0, 4, None, tags(&["aula"])).unwrap_err();
    assert!(matches!(
        empty_enrollment,
        ModelError::EmptySectionEnrollment { section_id } if section_id == "bad"
    ));

    let unsupported_section =
        Section::new("bad", "mate", vec!["g".into()], 0, 7, None, tags(&["aula"])).unwrap();
    let unsupported_errors = Institution::builder(base_week())
        .section(unsupported_section)
        .build()
        .unwrap_err();
    assert!(unsupported_errors.iter().any(|error| matches!(
        error,
        ModelError::UnsupportedWeeklyPeriods {
            weekly_periods: 7,
            ..
        }
    )));

    let result = Institution::builder(base_week())
        .section(
            Section::new(
                "ghost",
                "missing",
                vec!["missing-group".into()],
                0,
                2,
                None,
                tags(&[]),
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
        ModelError::UnknownStudentGroup { group_id, .. } if group_id == "missing-group"
    )));
}
