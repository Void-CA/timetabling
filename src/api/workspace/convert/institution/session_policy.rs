use crate::institution::model::{SessionLayoutRule, SessionPolicy};

use crate::api::workspace::dto::{SessionLayoutRuleDto, SessionPolicyDto};

pub(crate) fn session_policy_from_dto(dto: SessionPolicyDto) -> SessionPolicy {
    SessionPolicy {
        layout_rules: dto
            .layout_rules
            .into_iter()
            .map(|rule| SessionLayoutRule {
                weekly_periods: rule.weekly_periods,
                layout: rule.layout,
            })
            .collect(),
        max_session_periods: dto.max_session_periods,
        aligned_start_periods: dto.aligned_start_periods,
        allow_break_crossing: dto.allow_break_crossing,
        allow_eating_break_crossing: dto.allow_eating_break_crossing,
        distinct_days_threshold: dto.distinct_days_threshold,
    }
}

pub(crate) fn session_policy_to_dto(policy: &SessionPolicy) -> SessionPolicyDto {
    SessionPolicyDto {
        layout_rules: policy
            .layout_rules
            .iter()
            .map(|rule| SessionLayoutRuleDto {
                weekly_periods: rule.weekly_periods,
                layout: rule.layout.clone(),
            })
            .collect(),
        max_session_periods: policy.max_session_periods,
        aligned_start_periods: policy.aligned_start_periods.clone(),
        allow_break_crossing: policy.allow_break_crossing,
        allow_eating_break_crossing: policy.allow_eating_break_crossing,
        distinct_days_threshold: policy.distinct_days_threshold,
    }
}
