use crate::institution::model::TeacherLoadPolicy;

use crate::api::workspace::dto::TeacherLoadPolicyDto;

pub(crate) fn load_policy_from_dto(dto: TeacherLoadPolicyDto) -> TeacherLoadPolicy {
    TeacherLoadPolicy {
        recommended_weekly_periods: dto.recommended_weekly_periods,
        alert_after_weekly_periods: dto.alert_after_weekly_periods,
    }
}

pub(crate) fn load_policy_to_dto(policy: &TeacherLoadPolicy) -> TeacherLoadPolicyDto {
    TeacherLoadPolicyDto {
        recommended_weekly_periods: policy.recommended_weekly_periods,
        alert_after_weekly_periods: policy.alert_after_weekly_periods,
    }
}
