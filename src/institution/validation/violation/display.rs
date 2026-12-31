use std::fmt;

use crate::institution::display::weekday_label;

use super::model::{AssignmentRef, OverlapKind, Violation};

impl fmt::Display for OverlapKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Teacher(id) => write!(f, "docente '{id}'"),
            Self::Space(id) => write!(f, "espacio '{id}'"),
        }
    }
}

fn assignment_ref(reference: &AssignmentRef) -> String {
    format!("{}#{}", reference.group_id, reference.session_index)
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownGroup { group_id } => {
                write!(f, "grupo desconocido: '{group_id}'")
            }
            Self::InvalidSessionIndex {
                group_id,
                session_index,
                session_count,
            } => write!(
                f,
                "el grupo '{group_id}' no tiene sesión #{session_index} (tiene {session_count})"
            ),
            Self::DuplicateSession {
                group_id,
                session_index,
            } => write!(
                f,
                "el grupo '{group_id}' repite la sesión #{session_index}"
            ),
            Self::UnknownSpace {
                group_id,
                session_index,
                space_id,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} usa un espacio desconocido '{space_id}'"
            ),
            Self::UnknownTeacher {
                group_id,
                session_index,
                teacher_id,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} usa un docente desconocido '{teacher_id}'"
            ),
            Self::DayNotConfigured {
                group_id,
                session_index,
                weekday,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} está en un día no configurado: {}",
                weekday_label(*weekday)
            ),
            Self::InvalidStart {
                group_id,
                session_index,
                weekday,
                start,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} no inicia en un bloque académico el {} a las {start}",
                weekday_label(*weekday)
            ),
            Self::UnalignedStart {
                group_id,
                session_index,
                weekday,
                start,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} debe iniciar al comienzo del día o después de una pausa: {} {start}",
                weekday_label(*weekday)
            ),
            Self::ForbiddenPause {
                group_id,
                session_index,
                weekday,
                start,
                kind,
                pause_start,
                pause_end,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} del {} a las {start} cruza una pausa no permitida ({kind} {pause_start}–{pause_end})",
                weekday_label(*weekday)
            ),
            Self::NotEnoughDayLeft {
                group_id,
                session_index,
                weekday,
                start,
                periods,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} de {periods} períodos no cabe el {} desde las {start}",
                weekday_label(*weekday)
            ),
            Self::SameDaySessions {
                group_id,
                weekday,
            } => write!(
                f,
                "el grupo '{group_id}' tiene más de una sesión el {} sin excepción",
                weekday_label(*weekday)
            ),
            Self::ReservedWindowOverlap {
                group_id,
                session_index,
                weekday,
                start,
                end,
                reserved_start,
                reserved_end,
                purpose,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} ({} {start}–{end}) se solapa con la reserva '{purpose}' ({reserved_start}–{reserved_end})",
                weekday_label(*weekday)
            ),
            Self::Overlap {
                kind,
                weekday,
                first,
                second,
            } => write!(
                f,
                "solape de {kind} el {} entre {} y {}",
                weekday_label(*weekday),
                assignment_ref(first),
                assignment_ref(second)
            ),
            Self::TeacherUnavailable {
                teacher_id,
                group_id,
                session_index,
                weekday,
                start,
                end,
            } => write!(
                f,
                "el docente '{teacher_id}' no está disponible para {group_id}#{session_index} el {} {start}–{end}",
                weekday_label(*weekday)
            ),
            Self::SpaceUnavailable {
                space_id,
                group_id,
                session_index,
                weekday,
                start,
                end,
            } => write!(
                f,
                "el espacio '{space_id}' no está disponible para {group_id}#{session_index} el {} {start}–{end}",
                weekday_label(*weekday)
            ),
            Self::SpaceTooSmall {
                group_id,
                session_index,
                space_id,
                enrollment,
                capacity,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} no entra en '{space_id}': cupo {enrollment}, capacidad {capacity}"
            ),
            Self::SpaceKindMismatch {
                group_id,
                session_index,
                space_id,
                required_kind,
                actual_kind,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} requiere un espacio de tipo '{required_kind}' y '{space_id}' es de tipo '{actual_kind}'"
            ),
            Self::TeacherNotQualified {
                teacher_id,
                subject_id,
                area_id,
            } => write!(
                f,
                "el docente '{teacher_id}' no está habilitado en el área '{area_id}' de la materia '{subject_id}'"
            ),
            Self::FixedTeacherMismatch {
                group_id,
                session_index,
                expected,
                actual,
            } => write!(
                f,
                "la sesión {group_id}#{session_index} debe dictarse con '{expected}', no con '{actual}'"
            ),
            Self::TeacherInconsistent {
                group_id,
                first,
                second,
            } => write!(
                f,
                "el grupo '{group_id}' usa docentes distintos: '{first}' y '{second}'"
            ),
            Self::TeacherLoadExceeded {
                teacher_id,
                periods,
                limit,
            } => write!(
                f,
                "el docente '{teacher_id}' tiene {periods} períodos y supera el tope de {limit}"
            ),
        }
    }
}
