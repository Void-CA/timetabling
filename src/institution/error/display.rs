use std::fmt;

use crate::institution::display::weekday_label;

use super::model::ModelError;

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCalendar => write!(f, "el calendario semanal está vacío"),
            Self::EmptyId { entity } => write!(f, "la entidad {entity} tiene id vacío"),
            Self::EmptyName { entity, id } => {
                write!(f, "la entidad {entity} '{id}' tiene nombre vacío")
            }
            Self::DuplicateId { entity, id } => {
                write!(f, "id duplicado de {entity}: '{id}'")
            }
            Self::UnknownArea {
                subject_id,
                area_id,
            } => write!(
                f,
                "la materia '{subject_id}' referencia un área desconocida '{area_id}'"
            ),
            Self::UnknownTeacherArea {
                teacher_id,
                area_id,
            } => write!(
                f,
                "el docente '{teacher_id}' referencia un área desconocida '{area_id}'"
            ),
            Self::ZeroSpaceCapacity { space_id } => {
                write!(f, "el espacio '{space_id}' tiene capacidad cero")
            }
            Self::InvalidMaxGroupSize => {
                write!(f, "el tamaño máximo de grupo debe ser mayor que cero")
            }
            Self::InvalidSubjectPeriods {
                subject_id,
                weekly_periods,
            } => write!(
                f,
                "la materia '{subject_id}' tiene una carga semanal inválida: {weekly_periods} (debe ser mayor que cero)"
            ),
            Self::UnknownDemandSubject { subject_id } => write!(
                f,
                "la demanda referencia una materia desconocida '{subject_id}'"
            ),
            Self::EmptyDemandShift { subject_id } => write!(
                f,
                "la demanda de la materia '{subject_id}' no indica turno"
            ),
            Self::DuplicateDemand { subject_id, shift } => write!(
                f,
                "la demanda de la materia '{subject_id}' repite el turno '{shift}'"
            ),
            Self::InvalidDemandStudents { subject_id, shift } => write!(
                f,
                "la demanda de la materia '{subject_id}' en turno '{shift}' debe tener estudiantes mayores que cero"
            ),
            Self::UnknownSubject {
                group_id,
                subject_id,
            } => write!(
                f,
                "el grupo '{group_id}' referencia una materia desconocida '{subject_id}'"
            ),
            Self::UnknownTeacher {
                group_id,
                teacher_id,
            } => write!(
                f,
                "el grupo '{group_id}' referencia un docente desconocido '{teacher_id}'"
            ),
            Self::EmptyGroupShift { group_id } => {
                write!(f, "el grupo '{group_id}' no indica turno")
            }
            Self::InvalidGroupStudents { group_id } => {
                write!(f, "el grupo '{group_id}' debe tener estudiantes mayores que cero")
            }
            Self::UnsupportedWeeklyPeriods {
                group_id,
                weekly_periods,
            } => write!(
                f,
                "el grupo '{group_id}' tiene una carga semanal inválida: {weekly_periods} (debe ser mayor que cero)"
            ),
            Self::InvalidSessionLayoutOverride {
                group_id,
                weekly_periods,
                layout,
            } => write!(
                f,
                "el grupo '{group_id}' tiene un layout inválido {layout:?} para {weekly_periods} períodos semanales"
            ),
            Self::InvalidAvailabilityWindow {
                resource,
                id,
                weekday,
                start,
                end,
            } => write!(
                f,
                "ventana de disponibilidad inválida para {resource} '{id}': {} {start}–{end}",
                weekday_label(*weekday)
            ),
            Self::InvalidReservedWindow {
                weekday,
                start,
                end,
            } => write!(
                f,
                "reserva institucional inválida el {}: {start}–{end}",
                weekday_label(*weekday)
            ),
            Self::EmptyReservedPurpose {
                weekday,
                start,
                end,
            } => write!(
                f,
                "reserva institucional sin motivo el {}: {start}–{end}",
                weekday_label(*weekday)
            ),
        }
    }
}
