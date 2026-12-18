use std::collections::BTreeSet;

use crate::institution::error::ModelError;
use crate::institution::model::{Institution, SessionPolicy};

pub(super) fn validate_academic(institution: &Institution, errors: &mut Vec<ModelError>) {
    validate_session_policy(&institution.session_policy, errors);

    let program_ids: BTreeSet<&str> = institution
        .programs
        .iter()
        .map(|program| program.id.as_str())
        .collect();
    let subject_ids: BTreeSet<&str> = institution
        .subjects
        .iter()
        .map(|subject| subject.id.as_str())
        .collect();
    let plans: std::collections::BTreeMap<&str, &crate::institution::model::StudyPlan> =
        institution
            .study_plans
            .iter()
            .map(|plan| (plan.id.as_str(), plan))
            .collect();

    for plan in &institution.study_plans {
        if !program_ids.contains(plan.program_id.as_str()) {
            errors.push(ModelError::UnknownProgram {
                study_plan_id: plan.id.clone(),
                program_id: plan.program_id.clone(),
            });
        }

        if plan.levels.is_empty() {
            errors.push(ModelError::EmptyStudyPlanLevels {
                study_plan_id: plan.id.clone(),
            });
        }

        for (index, level) in plan.levels.iter().enumerate() {
            if level.trim().is_empty() {
                errors.push(ModelError::EmptyStudyPlanLevel {
                    study_plan_id: plan.id.clone(),
                    level: index as u32 + 1,
                });
            }
        }
    }

    let mut seen_entries = BTreeSet::new();

    for entry in &institution.curriculum {
        let Some(plan) = plans.get(entry.study_plan_id.as_str()) else {
            errors.push(ModelError::UnknownCurriculumPlan {
                study_plan_id: entry.study_plan_id.clone(),
                level: entry.level,
                subject_id: entry.subject_id.clone(),
            });
            continue;
        };

        if !subject_ids.contains(entry.subject_id.as_str()) {
            errors.push(ModelError::UnknownCurriculumSubject {
                study_plan_id: entry.study_plan_id.clone(),
                level: entry.level,
                subject_id: entry.subject_id.clone(),
            });
        }

        if entry.level == 0 || entry.level > plan.level_count() {
            errors.push(ModelError::InvalidCurriculumLevel {
                study_plan_id: entry.study_plan_id.clone(),
                subject_id: entry.subject_id.clone(),
                level: entry.level,
                level_count: plan.level_count(),
            });
        }

        if institution
            .session_policy
            .layout_for(entry.weekly_periods)
            .is_none()
        {
            errors.push(ModelError::UnsupportedCurriculumPeriods {
                study_plan_id: entry.study_plan_id.clone(),
                level: entry.level,
                subject_id: entry.subject_id.clone(),
                weekly_periods: entry.weekly_periods,
            });
        }

        if !seen_entries.insert((
            entry.study_plan_id.as_str(),
            entry.level,
            entry.subject_id.as_str(),
        )) {
            errors.push(ModelError::DuplicateCurriculumEntry {
                study_plan_id: entry.study_plan_id.clone(),
                level: entry.level,
                subject_id: entry.subject_id.clone(),
            });
        }
    }

    for cohort in &institution.cohorts {
        if cohort.students == Some(0) {
            errors.push(ModelError::InvalidCohortStudents {
                cohort_id: cohort.id.clone(),
            });
        }

        match (&cohort.study_plan_id, cohort.level) {
            (None, None) => {}
            (Some(plan_id), Some(level)) => match plans.get(plan_id.as_str()) {
                None => errors.push(ModelError::UnknownCohortStudyPlan {
                    cohort_id: cohort.id.clone(),
                    study_plan_id: plan_id.clone(),
                }),
                Some(plan) if level == 0 || level > plan.level_count() => {
                    errors.push(ModelError::InvalidCohortLevel {
                        cohort_id: cohort.id.clone(),
                        study_plan_id: plan_id.clone(),
                        level,
                        level_count: plan.level_count(),
                    });
                }
                Some(_) => {}
            },
            _ => errors.push(ModelError::IncompleteCohortPlan {
                cohort_id: cohort.id.clone(),
            }),
        }
    }
}

fn validate_session_policy(policy: &SessionPolicy, errors: &mut Vec<ModelError>) {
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
