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
