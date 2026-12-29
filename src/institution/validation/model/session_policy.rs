use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::SessionPolicy;

pub(super) fn validate_session_policy(policy: &SessionPolicy, errors: &mut Vec<ModelError>) {
    if policy.max_session_periods == 0 {
        errors.push(ModelError::InvalidSessionPolicy {
            message: "max_session_periods debe ser mayor que cero".to_string(),
        });
    }

    let mut seen_loads = BTreeSet::new();

    for rule in &policy.layout_rules {
        if rule.weekly_periods == 0 {
            errors.push(ModelError::InvalidSessionPolicy {
                message: "una regla de layout no puede tener carga semanal cero".to_string(),
            });
        }

        if !seen_loads.insert(rule.weekly_periods) {
            errors.push(ModelError::InvalidSessionPolicy {
                message: format!(
                    "hay más de una regla de layout para {} períodos semanales",
                    rule.weekly_periods
                ),
            });
        }

        if rule.layout.is_empty() {
            errors.push(ModelError::InvalidSessionPolicy {
                message: format!(
                    "la regla de {} períodos semanales tiene un layout vacío",
                    rule.weekly_periods
                ),
            });
        }

        if rule
            .layout
            .iter()
            .any(|periods| *periods == 0 || *periods > policy.max_session_periods)
        {
            errors.push(ModelError::InvalidSessionPolicy {
                message: format!(
                    "el layout de {} períodos contiene sesiones fuera de 1..={}",
                    rule.weekly_periods, policy.max_session_periods
                ),
            });
        }

        if rule.layout.iter().copied().sum::<u32>() != rule.weekly_periods {
            errors.push(ModelError::InvalidSessionPolicy {
                message: format!(
                    "el layout de {} períodos no suma la carga semanal",
                    rule.weekly_periods
                ),
            });
        }
    }

    if policy
        .aligned_start_periods
        .iter()
        .any(|periods| *periods == 0 || *periods > policy.max_session_periods)
    {
        errors.push(ModelError::InvalidSessionPolicy {
            message: format!(
                "aligned_start_periods contiene valores fuera de 1..={}",
                policy.max_session_periods
            ),
        });
    }
}
