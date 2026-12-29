use std::fmt;

use crate::institution::display::weekday_label;

use super::model::{AssignmentRef, OverlapKind, Violation};

impl fmt::Display for OverlapKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Teacher(id) => write!(f, "docente '{id}'"),
            Self::Space(id) => write!(f, "espacio '{id}'"),
            Self::StudentGroup(id) => write!(f, "grupo '{id}'"),
        }
    }
}

fn assignment_ref(reference: &AssignmentRef) -> String {
    format!("{}#{}", reference.section_id, reference.session_index)
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownSection { section_id } => {
                write!(f, "sección desconocida: '{section_id}'")
            }
            Self::InvalidSessionIndex {
                section_id,
                session_index,
                session_count,
            } => write!(
                f,
                "la sección '{section_id}' no tiene sesión #{session_index} (tiene {session_count})"
            ),
            Self::DuplicateSession {
                section_id,
                session_index,
            } => write!(
                f,
                "la sección '{section_id}' repite la sesión #{session_index}"
            ),
            Self::UnknownSpace {
                section_id,
                session_index,
                space_id,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} usa un espacio desconocido '{space_id}'"
            ),
            Self::UnknownTeacher {
                section_id,
                session_index,
                teacher_id,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} usa un docente desconocido '{teacher_id}'"
            ),
            Self::DayNotConfigured {
                section_id,
                session_index,
                weekday,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} está en un día no configurado: {}",
                weekday_label(*weekday)
            ),
            Self::InvalidStart {
                section_id,
                session_index,
                weekday,
                start,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} no inicia en un bloque académico el {} a las {start}",
                weekday_label(*weekday)
            ),
            Self::UnalignedStart {
                section_id,
                session_index,
                weekday,
                start,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} debe iniciar al comienzo del día o después de una pausa según la política de sesiones: {} {start}",
                weekday_label(*weekday)
            ),
            Self::ForbiddenPause {
                section_id,
                session_index,
                weekday,
                start,
                kind,
                pause_start,
                pause_end,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} del {} a las {start} cruza una pausa no permitida ({kind} {pause_start}–{pause_end})",
                weekday_label(*weekday)
            ),
            Self::NotEnoughDayLeft {
                section_id,
                session_index,
                weekday,
                start,
                periods,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} de {periods} períodos no cabe el {} desde las {start}",
                weekday_label(*weekday)
            ),
            Self::SameDaySessions {
                section_id,
                weekday,
            } => write!(
                f,
                "la sección '{section_id}' tiene más de una sesión el {} sin excepción",
                weekday_label(*weekday)
            ),
            Self::ReservedWindowOverlap {
                section_id,
                session_index,
                weekday,
                start,
                end,
                reserved_start,
                reserved_end,
                purpose,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} ({} {start}–{end}) se solapa con la reserva '{purpose}' ({reserved_start}–{reserved_end})",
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
                section_id,
                session_index,
                weekday,
                start,
                end,
            } => write!(
                f,
                "el docente '{teacher_id}' no está disponible para {section_id}#{session_index} el {} {start}–{end}",
                weekday_label(*weekday)
            ),
            Self::SpaceUnavailable {
                space_id,
                section_id,
                session_index,
                weekday,
                start,
                end,
            } => write!(
                f,
                "el espacio '{space_id}' no está disponible para {section_id}#{session_index} el {} {start}–{end}",
                weekday_label(*weekday)
            ),
            Self::SpaceTooSmall {
                section_id,
                session_index,
                space_id,
                enrollment,
                capacity,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} no entra en '{space_id}': matrícula {enrollment}, capacidad {capacity}"
            ),
            Self::MissingRequiredTag {
                section_id,
                session_index,
                space_id,
                tag,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} requiere el tag '{tag}' que falta en '{space_id}'"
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
                section_id,
                session_index,
                expected,
                actual,
            } => write!(
                f,
                "la sesión {section_id}#{session_index} debe dictarse con '{expected}', no con '{actual}'"
            ),
            Self::TeacherInconsistent {
                section_id,
                first,
                second,
            } => write!(
                f,
                "la sección '{section_id}' usa docentes distintos: '{first}' y '{second}'"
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
