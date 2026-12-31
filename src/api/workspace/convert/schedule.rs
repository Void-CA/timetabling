use crate::institution::validation::resolve_session_span_bounds;
use crate::temporal::Weekday;
use crate::workspace::Workspace;

use crate::api::workspace::dto::ScheduleEntryResponse;

pub(crate) fn schedule_to_dto(workspace: &Workspace) -> Vec<ScheduleEntryResponse> {
    let mut entries: Vec<(
        Weekday,
        crate::temporal::DTime,
        String,
        usize,
        ScheduleEntryResponse,
    )> = Vec::new();
    let policy = workspace.institution.session_policy();

    for assignment in workspace.plan.assignments() {
        let group = workspace.institution.group(&assignment.group_id);
        let periods = group
            .and_then(|group| group.session_layout_with(&policy))
            .and_then(|layout| layout.get(assignment.session_index).copied());
        let end = periods
            .and_then(|periods| {
                resolve_session_span_bounds(
                    &workspace.institution.calendar,
                    &policy,
                    assignment.weekday,
                    assignment.start,
                    periods,
                )
            })
            .map(|(_, end)| end.to_string());

        let entry = ScheduleEntryResponse {
            group_id: assignment.group_id.clone(),
            subject_id: group.map(|group| group.subject_id.clone()),
            session_index: assignment.session_index,
            weekday: assignment.weekday.name().to_string(),
            start: assignment.start.to_string(),
            end,
            periods,
            space_id: assignment.space_id.clone(),
            teacher_id: assignment.teacher_id.clone(),
        };

        entries.push((
            assignment.weekday,
            assignment.start,
            assignment.group_id.clone(),
            assignment.session_index,
            entry,
        ));
    }

    entries.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.cmp(&right.1))
            .then_with(|| left.2.cmp(&right.2))
            .then_with(|| left.3.cmp(&right.3))
    });

    entries
        .into_iter()
        .map(|(_, _, _, _, entry)| entry)
        .collect()
}
