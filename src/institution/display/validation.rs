use std::fmt;

use crate::institution::error::ModelError;
use crate::institution::validation::{AssignmentRef, OverlapKind, ValidationReport, Violation};

use super::weekday_label;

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
            Self::UnknownCohort {
                group_id,
                cohort_id,
            } => write!(
                f,
                "el grupo '{group_id}' referencia una cohorte desconocida '{cohort_id}'"
            ),
            Self::UnknownStudentGroup {
                section_id,
                group_id,
            } => write!(
                f,
                "la sección '{section_id}' referencia un grupo desconocido '{group_id}'"
            ),
            Self::DuplicateStudentGroup {
                section_id,
                group_id,
            } => write!(f, "la sección '{section_id}' repite el grupo '{group_id}'"),
            Self::UnknownSubject {
                section_id,
                subject_id,
            } => write!(
                f,
                "la sección '{section_id}' referencia una materia desconocida '{subject_id}'"
            ),
            Self::UnknownTeacher {
                section_id,
                teacher_id,
            } => write!(
                f,
                "la sección '{section_id}' referencia un docente desconocido '{teacher_id}'"
            ),
            Self::UnknownTeacherArea {
                teacher_id,
                area_id,
            } => write!(
                f,
                "el docente '{teacher_id}' referencia un área desconocida '{area_id}'"
            ),
            Self::ZeroGroupSize { group_id } => {
                write!(f, "el grupo '{group_id}' tiene tamaño cero")
            }
            Self::ZeroSpaceCapacity { space_id } => {
                write!(f, "el espacio '{space_id}' tiene capacidad cero")
            }
            Self::EmptySectionEnrollment { section_id } => write!(
                f,
                "la sección '{section_id}' no tiene grupos ni alumnos irregulares"
            ),
            Self::UnsupportedWeeklyPeriods {
                section_id,
                weekly_periods,
            } => write!(
                f,
                "la sección '{section_id}' tiene carga semanal no soportada por la política de sesiones: {weekly_periods}"
            ),
            Self::InvalidSessionLayoutOverride {
                section_id,
                weekly_periods,
                layout,
            } => write!(
                f,
                "la sección '{section_id}' tiene un layout inválido {layout:?} para {weekly_periods} períodos semanales"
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
            Self::InvalidSessionPolicy { message } => {
                write!(f, "política de sesiones inválida: {message}")
            }
            Self::UnknownProgram {
                study_plan_id,
                program_id,
            } => write!(
                f,
                "el plan de estudios '{study_plan_id}' referencia un programa desconocido '{program_id}'"
            ),
            Self::EmptyStudyPlanLevels { study_plan_id } => {
                write!(f, "el plan de estudios '{study_plan_id}' no define niveles")
            }
            Self::EmptyStudyPlanLevel {
                study_plan_id,
                level,
            } => write!(
                f,
                "el plan de estudios '{study_plan_id}' tiene un nivel vacío en la posición {level}"
            ),
            Self::UnknownCohortStudyPlan {
                cohort_id,
                study_plan_id,
            } => write!(
                f,
                "la cohorte '{cohort_id}' referencia un plan de estudios desconocido '{study_plan_id}'"
            ),
            Self::IncompleteCohortPlan { cohort_id } => write!(
                f,
                "la cohorte '{cohort_id}' debe indicar plan de estudios y nivel juntos"
            ),
            Self::InvalidCohortLevel {
                cohort_id,
                study_plan_id,
                level,
                level_count,
            } => write!(
                f,
                "la cohorte '{cohort_id}' referencia el nivel {level} inexistente en el plan '{study_plan_id}' (tiene {level_count})"
            ),
            Self::InvalidCohortStudents { cohort_id } => write!(
                f,
                "la cohorte '{cohort_id}' no puede tener una matrícula igual a cero"
            ),
            Self::UnknownCurriculumPlan {
                study_plan_id,
                level,
                subject_id,
            } => write!(
                f,
                "la entrada curricular {study_plan_id} · nivel {level} · '{subject_id}' referencia un plan de estudios desconocido"
            ),
            Self::InvalidCurriculumLevel {
                study_plan_id,
                subject_id,
                level,
                level_count,
            } => write!(
                f,
                "la entrada curricular {study_plan_id} · '{subject_id}' referencia el nivel {level} inexistente (el plan tiene {level_count})"
            ),
            Self::UnknownCurriculumSubject {
                study_plan_id,
                level,
                subject_id,
            } => write!(
                f,
                "la entrada curricular {study_plan_id} · nivel {level} referencia una materia desconocida '{subject_id}'"
            ),
            Self::DuplicateCurriculumEntry {
                study_plan_id,
                level,
                subject_id,
            } => write!(
                f,
                "el plan '{study_plan_id}' repite la materia '{subject_id}' en el nivel {level}"
            ),
            Self::UnsupportedCurriculumPeriods {
                study_plan_id,
                level,
                subject_id,
                weekly_periods,
            } => write!(
                f,
                "la entrada curricular {study_plan_id} · nivel {level} · '{subject_id}' tiene carga {weekly_periods} no soportada por la política de sesiones"
            ),
        }
    }
}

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

impl fmt::Display for ValidationReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.is_valid() {
            "VÁLIDA"
        } else {
            "INVÁLIDA"
        };
        let mut lines = vec![format!("Validación: {status}")];

        if !self.model_errors.is_empty() {
            lines.push(format!("Errores de modelo ({}):", self.model_errors.len()));
            lines.extend(self.model_errors.iter().map(|error| format!("  - {error}")));
        }

        if !self.violations.is_empty() {
            lines.push(format!("Violaciones ({}):", self.violations.len()));
            lines.extend(
                self.violations
                    .iter()
                    .map(|violation| format!("  - {violation}")),
            );
        }

        if !self.unplaced.is_empty() {
            lines.push(format!("Sesiones sin ubicar ({}):", self.unplaced.len()));
            lines.extend(self.unplaced.iter().map(|unplaced| {
                format!(
                    "  - {} sesión #{} ({} períodos)",
                    unplaced.section_id, unplaced.session_index, unplaced.periods
                )
            }));
        }

        if self.is_valid() {
            lines.push("Sin errores ni violaciones.".to_string());
        }

        write!(f, "{}", lines.join("\n"))
    }
}
