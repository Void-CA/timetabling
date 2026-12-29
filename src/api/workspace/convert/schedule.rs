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

    for assignment in workspace.plan.assignments() {
        let section = workspace.institution.section(&assignment.section_id);
        let policy = &workspace.institution.session_policy;
        let periods = section
            .and_then(|section| section.session_layout_with(policy))
            .and_then(|layout| layout.get(assignment.session_index).copied());
        let end = periods
            .and_then(|periods| {
                resolve_session_span_bounds(
                    &workspace.institution.calendar,
                    policy,
                    assignment.weekday,
                    assignment.start,
                    periods,
                )
            })
            .map(|(_, end)| end.to_string());

        let entry = ScheduleEntryResponse {
            section_id: assignment.section_id.clone(),
            subject_id: section.map(|section| section.subject_id.clone()),
            session_index: assignment.session_index,
            weekday: assignment.weekday.name().to_string(),
            start: assignment.start.to_string(),
            end,
            periods,
            space_id: assignment.space_id.clone(),
            teacher_id: assignment.teacher_id.clone(),
            group_ids: section
                .map(|section| section.student_group_ids.clone())
                .unwrap_or_default(),
        };

        entries.push((
            assignment.weekday,
            assignment.start,
            assignment.section_id.clone(),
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
