use std::collections::{BTreeMap, BTreeSet};

use crate::temporal::{BlockKind, DTime, DaySchedule, WeekCalendar, Weekday};

use super::model::{
    AvailabilityWindow, Institution, Section, Space, StudentGroup, Subject, Teacher,
    session_layout, valid_session_layout_override,
};
use super::plan::{SessionAssignment, WeeklyPlan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    EmptyCalendar,
    EmptyId {
        entity: &'static str,
    },
    EmptyName {
        entity: &'static str,
        id: String,
    },
    DuplicateId {
        entity: &'static str,
        id: String,
    },
    UnknownArea {
        subject_id: String,
        area_id: String,
    },
    UnknownCohort {
        group_id: String,
        cohort_id: String,
    },
    UnknownStudentGroup {
        section_id: String,
        group_id: String,
    },
    DuplicateStudentGroup {
        section_id: String,
        group_id: String,
    },
    UnknownSubject {
        section_id: String,
        subject_id: String,
    },
    UnknownTeacher {
        section_id: String,
        teacher_id: String,
    },
    UnknownTeacherArea {
        teacher_id: String,
        area_id: String,
    },
    ZeroGroupSize {
        group_id: String,
    },
    ZeroSpaceCapacity {
        space_id: String,
    },
    EmptySectionEnrollment {
        section_id: String,
    },
    UnsupportedWeeklyPeriods {
        section_id: String,
        weekly_periods: u32,
    },
    InvalidSessionLayoutOverride {
        section_id: String,
        weekly_periods: u32,
        layout: Vec<u32>,
    },
    InvalidAvailabilityWindow {
        resource: &'static str,
        id: String,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    InvalidReservedWindow {
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    EmptyReservedPurpose {
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentRef {
    pub section_id: String,
    pub session_index: usize,
}

impl AssignmentRef {
    fn new(section_id: &str, session_index: usize) -> Self {
        Self {
            section_id: section_id.to_string(),
            session_index,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnplacedSession {
    pub section_id: String,
    pub session_index: usize,
    pub periods: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlapKind {
    Teacher(String),
    Space(String),
    StudentGroup(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    UnknownSection {
        section_id: String,
    },
    InvalidSessionIndex {
        section_id: String,
        session_index: usize,
        session_count: usize,
    },
    DuplicateSession {
        section_id: String,
        session_index: usize,
    },
    UnknownSpace {
        section_id: String,
        session_index: usize,
        space_id: String,
    },
    UnknownTeacher {
        section_id: String,
        session_index: usize,
        teacher_id: String,
    },
    DayNotConfigured {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
    },
    InvalidStart {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
    },
    UnalignedStart {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
    },
    ForbiddenPause {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        kind: BlockKind,
        pause_start: DTime,
        pause_end: DTime,
    },
    NotEnoughDayLeft {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        periods: u32,
    },
    SameDaySessions {
        section_id: String,
        weekday: Weekday,
    },
    ReservedWindowOverlap {
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
        reserved_start: DTime,
        reserved_end: DTime,
        purpose: String,
    },
    Overlap {
        kind: OverlapKind,
        weekday: Weekday,
        first: AssignmentRef,
        second: AssignmentRef,
    },
    TeacherUnavailable {
        teacher_id: String,
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    SpaceUnavailable {
        space_id: String,
        section_id: String,
        session_index: usize,
        weekday: Weekday,
        start: DTime,
        end: DTime,
    },
    SpaceTooSmall {
        section_id: String,
        session_index: usize,
        space_id: String,
        enrollment: u32,
        capacity: u32,
    },
    MissingRequiredTag {
        section_id: String,
        session_index: usize,
        space_id: String,
        tag: String,
    },
    TeacherNotQualified {
        teacher_id: String,
        subject_id: String,
        area_id: String,
    },
    FixedTeacherMismatch {
        section_id: String,
        session_index: usize,
        expected: String,
        actual: String,
    },
    TeacherInconsistent {
        section_id: String,
        first: String,
        second: String,
    },
    TeacherLoadExceeded {
        teacher_id: String,
        periods: u32,
        limit: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ValidationReport {
    pub model_errors: Vec<ModelError>,
    pub violations: Vec<Violation>,
    pub unplaced: Vec<UnplacedSession>,
}

impl ValidationReport {
    pub fn is_valid(&self) -> bool {
        self.model_errors.is_empty() && self.violations.is_empty() && self.unplaced.is_empty()
    }
}

pub struct Validator;

impl Validator {
    pub fn model(institution: &Institution) -> Vec<ModelError> {
        validate_model(institution)
    }

    pub fn validate(institution: &Institution, plan: &WeeklyPlan) -> ValidationReport {
        let model_errors = validate_model(institution);

        if !model_errors.is_empty() {
            return ValidationReport {
                model_errors,
                violations: Vec::new(),
                unplaced: Vec::new(),
            };
        }

        let mut violations = Vec::new();
        let unplaced = collect_unplaced(institution, plan, &mut violations);
        let resolved = validate_assignments(institution, plan, &mut violations);

        validate_same_day_distribution(&resolved, institution, &mut violations);
        validate_overlaps(&resolved, &mut violations);
        validate_teacher_load_caps(&resolved, institution, &mut violations);

        ValidationReport {
            model_errors,
            violations,
            unplaced,
        }
    }
}

fn validate_model(institution: &Institution) -> Vec<ModelError> {
    let mut errors = Vec::new();

    if institution.calendar.is_empty() {
        errors.push(ModelError::EmptyCalendar);
    }

    for window in institution.calendar.reserved() {
        if window.start >= window.end {
            errors.push(ModelError::InvalidReservedWindow {
                weekday: window.weekday,
                start: window.start,
                end: window.end,
            });
        }

        if window.purpose.trim().is_empty() {
            errors.push(ModelError::EmptyReservedPurpose {
                weekday: window.weekday,
                start: window.start,
                end: window.end,
            });
        }
    }

    check_unique_ids(
        "area",
        institution.areas.iter().map(|area| area.id.as_str()),
        &mut errors,
    );
    check_unique_ids(
        "subject",
        institution
            .subjects
            .iter()
            .map(|subject| subject.id.as_str()),
        &mut errors,
    );
    check_unique_ids(
        "cohort",
        institution.cohorts.iter().map(|cohort| cohort.id.as_str()),
        &mut errors,
    );
    check_unique_ids(
        "student_group",
        institution
            .student_groups
            .iter()
            .map(|group| group.id.as_str()),
        &mut errors,
    );
    check_unique_ids(
        "space",
        institution.spaces.iter().map(|space| space.id.as_str()),
        &mut errors,
    );
    check_unique_ids(
        "teacher",
        institution
            .teachers
            .iter()
            .map(|teacher| teacher.id.as_str()),
        &mut errors,
    );
    check_unique_ids(
        "section",
        institution
            .sections
            .iter()
            .map(|section| section.id.as_str()),
        &mut errors,
    );

    check_names(
        "area",
        &institution.areas,
        |area| (&area.id, &area.name),
        &mut errors,
    );
    check_names(
        "subject",
        &institution.subjects,
        |subject| (&subject.id, &subject.name),
        &mut errors,
    );
    check_names(
        "cohort",
        &institution.cohorts,
        |cohort| (&cohort.id, &cohort.name),
        &mut errors,
    );
    check_names(
        "space",
        &institution.spaces,
        |space| (&space.id, &space.name),
        &mut errors,
    );
    check_names(
        "teacher",
        &institution.teachers,
        |teacher| (&teacher.id, &teacher.name),
        &mut errors,
    );

    let area_ids: BTreeSet<&str> = institution
        .areas
        .iter()
        .map(|area| area.id.as_str())
        .collect();
    let cohort_ids: BTreeSet<&str> = institution
        .cohorts
        .iter()
        .map(|cohort| cohort.id.as_str())
        .collect();
    let group_ids: BTreeSet<&str> = institution
        .student_groups
        .iter()
        .map(|group| group.id.as_str())
        .collect();
    let teacher_ids: BTreeSet<&str> = institution
        .teachers
        .iter()
        .map(|teacher| teacher.id.as_str())
        .collect();

    for subject in &institution.subjects {
        if !area_ids.contains(subject.area_id.as_str()) {
            errors.push(ModelError::UnknownArea {
                subject_id: subject.id.clone(),
                area_id: subject.area_id.clone(),
            });
        }
    }

    for group in &institution.student_groups {
        if group.size == 0 {
            errors.push(ModelError::ZeroGroupSize {
                group_id: group.id.clone(),
            });
        }

        if !cohort_ids.contains(group.cohort_id.as_str()) {
            errors.push(ModelError::UnknownCohort {
                group_id: group.id.clone(),
                cohort_id: group.cohort_id.clone(),
            });
        }
    }

    for space in &institution.spaces {
        if space.capacity == 0 {
            errors.push(ModelError::ZeroSpaceCapacity {
                space_id: space.id.clone(),
            });
        }

        validate_availability(
            "space",
            &space.id,
            space.availability.as_deref(),
            &mut errors,
        );
    }

    for teacher in &institution.teachers {
        for area_id in &teacher.areas {
            if !area_ids.contains(area_id.as_str()) {
                errors.push(ModelError::UnknownTeacherArea {
                    teacher_id: teacher.id.clone(),
                    area_id: area_id.clone(),
                });
            }
        }

        validate_availability(
            "teacher",
            &teacher.id,
            teacher.availability.as_deref(),
            &mut errors,
        );
    }

    let subject_ids: BTreeSet<&str> = institution
        .subjects
        .iter()
        .map(|subject| subject.id.as_str())
        .collect();

    for section in &institution.sections {
        if !subject_ids.contains(section.subject_id.as_str()) {
            errors.push(ModelError::UnknownSubject {
                section_id: section.id.clone(),
                subject_id: section.subject_id.clone(),
            });
        }

        let mut seen_groups = BTreeSet::new();

        for group_id in &section.student_group_ids {
            if !seen_groups.insert(group_id.as_str()) {
                errors.push(ModelError::DuplicateStudentGroup {
                    section_id: section.id.clone(),
                    group_id: group_id.clone(),
                });
            }

            if !group_ids.contains(group_id.as_str()) {
                errors.push(ModelError::UnknownStudentGroup {
                    section_id: section.id.clone(),
                    group_id: group_id.clone(),
                });
            }
        }

        if section.student_group_ids.is_empty() && section.irregular_students == 0 {
            errors.push(ModelError::EmptySectionEnrollment {
                section_id: section.id.clone(),
            });
        }

        if let Some(teacher_id) = &section.teacher_id
            && !teacher_ids.contains(teacher_id.as_str())
        {
            errors.push(ModelError::UnknownTeacher {
                section_id: section.id.clone(),
                teacher_id: teacher_id.clone(),
            });
        }

        if session_layout(section.weekly_periods).is_none() {
            errors.push(ModelError::UnsupportedWeeklyPeriods {
                section_id: section.id.clone(),
                weekly_periods: section.weekly_periods,
            });
        }

        if let Some(layout) = &section.session_layout_override
            && !valid_session_layout_override(section.weekly_periods, layout)
        {
            errors.push(ModelError::InvalidSessionLayoutOverride {
                section_id: section.id.clone(),
                weekly_periods: section.weekly_periods,
                layout: layout.clone(),
            });
        }
    }

    errors
}

fn check_unique_ids<'a>(
    entity: &'static str,
    ids: impl Iterator<Item = &'a str>,
    errors: &mut Vec<ModelError>,
) {
    let mut seen = BTreeSet::new();

    for id in ids {
        if id.trim().is_empty() {
            errors.push(ModelError::EmptyId { entity });
        }

        if !seen.insert(id) {
            errors.push(ModelError::DuplicateId {
                entity,
                id: id.to_string(),
            });
        }
    }
}

fn check_names<T>(
    entity: &'static str,
    items: &[T],
    fields: impl Fn(&T) -> (&String, &String),
    errors: &mut Vec<ModelError>,
) {
    for item in items {
        let (id, name) = fields(item);

        if name.trim().is_empty() {
            errors.push(ModelError::EmptyName {
                entity,
                id: id.clone(),
            });
        }
    }
}

fn validate_availability(
    resource: &'static str,
    id: &str,
    availability: Option<&[AvailabilityWindow]>,
    errors: &mut Vec<ModelError>,
) {
    let Some(windows) = availability else {
        return;
    };

    for window in windows {
        if window.start >= window.end {
            errors.push(ModelError::InvalidAvailabilityWindow {
                resource,
                id: id.to_string(),
                weekday: window.weekday,
                start: window.start,
                end: window.end,
            });
        }
    }
}

fn collect_unplaced(
    institution: &Institution,
    plan: &WeeklyPlan,
    violations: &mut Vec<Violation>,
) -> Vec<UnplacedSession> {
    let sections: BTreeMap<&str, &Section> = institution
        .sections
        .iter()
        .map(|section| (section.id.as_str(), section))
        .collect();

    let mut assigned: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();

    for assignment in plan.assignments() {
        let Some(section) = sections.get(assignment.section_id.as_str()) else {
            violations.push(Violation::UnknownSection {
                section_id: assignment.section_id.clone(),
            });
            continue;
        };

        let Some(layout) = section.session_layout() else {
            continue;
        };

        if assignment.session_index >= layout.len() {
            violations.push(Violation::InvalidSessionIndex {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                session_count: layout.len(),
            });
            continue;
        }

        if !assigned
            .entry(section.id.as_str())
            .or_default()
            .insert(assignment.session_index)
        {
            violations.push(Violation::DuplicateSession {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
            });
        }
    }

    let mut unplaced = Vec::new();

    for section in &institution.sections {
        let Some(layout) = section.session_layout() else {
            continue;
        };

        let placed = assigned.get(section.id.as_str());

        for (session_index, periods) in layout.iter().enumerate() {
            if !placed.is_some_and(|indices| indices.contains(&session_index)) {
                unplaced.push(UnplacedSession {
                    section_id: section.id.clone(),
                    session_index,
                    periods: *periods,
                });
            }
        }
    }

    unplaced
}

#[derive(Debug)]
struct Resolved {
    section_id: String,
    session_index: usize,
    weekday: Weekday,
    start: DTime,
    end: DTime,
    periods: u32,
    space_id: String,
    teacher_id: String,
    group_ids: Vec<String>,
}

#[derive(Debug)]
enum SpanError {
    DayNotConfigured,
    InvalidStart,
    UnalignedStart,
    ForbiddenPause {
        kind: BlockKind,
        start: DTime,
        end: DTime,
    },
    NotEnoughDayLeft,
}

#[derive(Debug, Clone, Copy)]
struct Span {
    start: DTime,
    end: DTime,
}

fn validate_assignments(
    institution: &Institution,
    plan: &WeeklyPlan,
    violations: &mut Vec<Violation>,
) -> Vec<Resolved> {
    let sections: BTreeMap<&str, &Section> = institution
        .sections
        .iter()
        .map(|section| (section.id.as_str(), section))
        .collect();
    let subjects: BTreeMap<&str, &Subject> = institution
        .subjects
        .iter()
        .map(|subject| (subject.id.as_str(), subject))
        .collect();
    let spaces: BTreeMap<&str, &Space> = institution
        .spaces
        .iter()
        .map(|space| (space.id.as_str(), space))
        .collect();
    let teachers: BTreeMap<&str, &Teacher> = institution
        .teachers
        .iter()
        .map(|teacher| (teacher.id.as_str(), teacher))
        .collect();
    let groups: BTreeMap<&str, &StudentGroup> = institution
        .student_groups
        .iter()
        .map(|group| (group.id.as_str(), group))
        .collect();

    let mut resolved = Vec::new();
    let mut first_teacher_by_section: BTreeMap<String, String> = BTreeMap::new();
    let mut seen = BTreeSet::new();

    for assignment in plan.assignments() {
        let Some(section) = sections.get(assignment.section_id.as_str()) else {
            // El error de sección desconocida ya se reporta en collect_unplaced.
            continue;
        };

        let Some(layout) = section.session_layout() else {
            continue;
        };

        if assignment.session_index >= layout.len() {
            continue;
        }

        if !seen.insert((section.id.as_str(), assignment.session_index)) {
            continue;
        }

        let periods = layout[assignment.session_index];

        let Some(teacher) = teachers.get(assignment.teacher_id.as_str()).copied() else {
            violations.push(Violation::UnknownTeacher {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                teacher_id: assignment.teacher_id.clone(),
            });
            continue;
        };

        let Some(space) = spaces.get(assignment.space_id.as_str()).copied() else {
            violations.push(Violation::UnknownSpace {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                space_id: assignment.space_id.clone(),
            });
            continue;
        };

        validate_section_teacher(
            section,
            assignment,
            teacher,
            &subjects,
            &mut first_teacher_by_section,
            violations,
        );

        let span = match resolve_span(
            &institution.calendar,
            assignment.weekday,
            assignment.start,
            periods,
        ) {
            Ok(span) => span,
            Err(error) => {
                push_span_violation(section, assignment, periods, error, violations);
                continue;
            }
        };

        if let Some(reserved) = institution
            .calendar
            .reserved()
            .iter()
            .find(|window| window.overlaps(assignment.weekday, span.start, span.end))
        {
            violations.push(Violation::ReservedWindowOverlap {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                weekday: assignment.weekday,
                start: span.start,
                end: span.end,
                reserved_start: reserved.start,
                reserved_end: reserved.end,
                purpose: reserved.purpose.clone(),
            });
            continue;
        }

        validate_assignment_resources(
            section, assignment, span, space, teacher, &groups, violations,
        );

        resolved.push(Resolved {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
            periods,
            space_id: assignment.space_id.clone(),
            teacher_id: assignment.teacher_id.clone(),
            group_ids: section.student_group_ids.clone(),
        });
    }

    resolved
}

fn validate_section_teacher(
    section: &Section,
    assignment: &SessionAssignment,
    teacher: &Teacher,
    subjects: &BTreeMap<&str, &Subject>,
    first_teacher_by_section: &mut BTreeMap<String, String>,
    violations: &mut Vec<Violation>,
) {
    if let Some(expected) = &section.teacher_id
        && expected != &assignment.teacher_id
    {
        violations.push(Violation::FixedTeacherMismatch {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            expected: expected.clone(),
            actual: assignment.teacher_id.clone(),
        });
    }

    if let Some(first) = first_teacher_by_section.get(section.id.as_str()) {
        if first != &assignment.teacher_id {
            violations.push(Violation::TeacherInconsistent {
                section_id: section.id.clone(),
                first: first.clone(),
                second: assignment.teacher_id.clone(),
            });
        }
    } else {
        first_teacher_by_section.insert(section.id.clone(), assignment.teacher_id.clone());
    }

    if let Some(subject) = subjects.get(section.subject_id.as_str())
        && !teacher.areas.contains(&subject.area_id)
    {
        violations.push(Violation::TeacherNotQualified {
            teacher_id: teacher.id.clone(),
            subject_id: subject.id.clone(),
            area_id: subject.area_id.clone(),
        });
    }
}

fn validate_assignment_resources(
    section: &Section,
    assignment: &SessionAssignment,
    span: Span,
    space: &Space,
    teacher: &Teacher,
    groups: &BTreeMap<&str, &StudentGroup>,
    violations: &mut Vec<Violation>,
) {
    if let Some(windows) = &teacher.availability
        && !windows
            .iter()
            .any(|window| window.contains(assignment.weekday, span.start, span.end))
    {
        violations.push(Violation::TeacherUnavailable {
            teacher_id: teacher.id.clone(),
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
        });
    }

    if let Some(windows) = &space.availability
        && !windows
            .iter()
            .any(|window| window.contains(assignment.weekday, span.start, span.end))
    {
        violations.push(Violation::SpaceUnavailable {
            space_id: space.id.clone(),
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: span.start,
            end: span.end,
        });
    }

    let enrollment = section
        .student_group_ids
        .iter()
        .map(|group_id| groups.get(group_id.as_str()).map_or(0, |group| group.size))
        .sum::<u32>()
        + section.irregular_students;

    if space.capacity < enrollment {
        violations.push(Violation::SpaceTooSmall {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            space_id: space.id.clone(),
            enrollment,
            capacity: space.capacity,
        });
    }

    for tag in &section.required_tags {
        if !space.tags.contains(tag) {
            violations.push(Violation::MissingRequiredTag {
                section_id: section.id.clone(),
                session_index: assignment.session_index,
                space_id: space.id.clone(),
                tag: tag.clone(),
            });
        }
    }
}

fn push_span_violation(
    section: &Section,
    assignment: &SessionAssignment,
    periods: u32,
    error: SpanError,
    violations: &mut Vec<Violation>,
) {
    match error {
        SpanError::DayNotConfigured => violations.push(Violation::DayNotConfigured {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
        }),
        SpanError::InvalidStart => violations.push(Violation::InvalidStart {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
        }),
        SpanError::UnalignedStart => violations.push(Violation::UnalignedStart {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
        }),
        SpanError::ForbiddenPause {
            kind,
            start: pause_start,
            end: pause_end,
        } => violations.push(Violation::ForbiddenPause {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
            kind,
            pause_start,
            pause_end,
        }),
        SpanError::NotEnoughDayLeft => violations.push(Violation::NotEnoughDayLeft {
            section_id: section.id.clone(),
            session_index: assignment.session_index,
            weekday: assignment.weekday,
            start: assignment.start,
            periods,
        }),
    }
}

fn resolve_span(
    calendar: &WeekCalendar,
    weekday: Weekday,
    start: DTime,
    periods: u32,
) -> Result<Span, SpanError> {
    let Some(day) = calendar.day(weekday) else {
        return Err(SpanError::DayNotConfigured);
    };

    resolve_span_in_day(day, start, periods)
}

fn resolve_span_in_day(day: &DaySchedule, start: DTime, periods: u32) -> Result<Span, SpanError> {
    let blocks = day.blocks();
    let Some(start_index) = blocks
        .iter()
        .position(|block| block.start() == start && block.is_academic())
    else {
        return Err(SpanError::InvalidStart);
    };

    if periods == 2 && start_index > 0 {
        let previous = blocks[start_index - 1].kind();

        if !matches!(previous, BlockKind::Break | BlockKind::EatingBreak) {
            return Err(SpanError::UnalignedStart);
        }
    }

    let mut remaining = periods;

    for block in &blocks[start_index..] {
        if block.is_academic() {
            remaining -= 1;

            if remaining == 0 {
                return Ok(Span {
                    start,
                    end: block.end(),
                });
            }
        } else {
            match block.kind() {
                BlockKind::Break => {}
                kind => {
                    return Err(SpanError::ForbiddenPause {
                        kind,
                        start: block.start(),
                        end: block.end(),
                    });
                }
            }
        }
    }

    Err(SpanError::NotEnoughDayLeft)
}

fn validate_same_day_distribution(
    resolved: &[Resolved],
    institution: &Institution,
    violations: &mut Vec<Violation>,
) {
    let mut seen: BTreeSet<(&str, Weekday)> = BTreeSet::new();
    let mut reported: BTreeSet<&str> = BTreeSet::new();

    for item in resolved {
        let Some(section) = institution.section(&item.section_id) else {
            continue;
        };

        if section.weekly_periods <= 3 || section.allow_same_day_sessions {
            continue;
        }

        if !seen.insert((item.section_id.as_str(), item.weekday))
            && reported.insert(item.section_id.as_str())
        {
            violations.push(Violation::SameDaySessions {
                section_id: item.section_id.clone(),
                weekday: item.weekday,
            });
        }
    }
}

fn validate_overlaps(resolved: &[Resolved], violations: &mut Vec<Violation>) {
    for (index, first) in resolved.iter().enumerate() {
        for second in &resolved[index + 1..] {
            if first.weekday != second.weekday {
                continue;
            }

            if !(first.start < second.end && second.start < first.end) {
                continue;
            }

            let first_ref = AssignmentRef::new(&first.section_id, first.session_index);
            let second_ref = AssignmentRef::new(&second.section_id, second.session_index);

            if first.teacher_id == second.teacher_id {
                violations.push(Violation::Overlap {
                    kind: OverlapKind::Teacher(first.teacher_id.clone()),
                    weekday: first.weekday,
                    first: first_ref.clone(),
                    second: second_ref.clone(),
                });
            }

            if first.space_id == second.space_id {
                violations.push(Violation::Overlap {
                    kind: OverlapKind::Space(first.space_id.clone()),
                    weekday: first.weekday,
                    first: first_ref.clone(),
                    second: second_ref.clone(),
                });
            }

            let second_groups: BTreeSet<&str> =
                second.group_ids.iter().map(String::as_str).collect();

            for group_id in &first.group_ids {
                if second_groups.contains(group_id.as_str()) {
                    violations.push(Violation::Overlap {
                        kind: OverlapKind::StudentGroup(group_id.clone()),
                        weekday: first.weekday,
                        first: first_ref.clone(),
                        second: second_ref.clone(),
                    });
                }
            }
        }
    }
}

fn validate_teacher_load_caps(
    resolved: &[Resolved],
    institution: &Institution,
    violations: &mut Vec<Violation>,
) {
    let mut loads: BTreeMap<&str, u32> = BTreeMap::new();

    for item in resolved {
        *loads.entry(item.teacher_id.as_str()).or_default() += item.periods;
    }

    for (teacher_id, periods) in loads {
        let Some(teacher) = institution.teacher(teacher_id) else {
            continue;
        };

        if let Some(limit) = teacher.max_weekly_periods
            && periods > limit
        {
            violations.push(Violation::TeacherLoadExceeded {
                teacher_id: teacher.id.clone(),
                periods,
                limit,
            });
        }
    }
}
