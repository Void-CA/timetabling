use std::fmt;

use super::TemplateError;
use super::pause::PauseRule;

impl fmt::Display for PauseRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.kind(), self.duration())
    }
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemplateError::ZeroPeriod => {
                f.write_str("el período académico no puede tener duración cero")
            }
            TemplateError::ZeroGroupSize => {
                f.write_str("un grupo debe tener al menos un período académico")
            }
            TemplateError::ZeroPause => f.write_str("una pausa no puede tener duración cero"),
            TemplateError::InvalidPauseKind => {
                f.write_str("una pausa solo puede ser un descanso o un almuerzo")
            }
            TemplateError::InvalidPauseWindow { earliest, latest } => {
                write!(
                    f,
                    "la ventana de inicio {earliest}–{latest} no tiene un orden válido"
                )
            }
            TemplateError::PeriodExceedsDay { period, span } => {
                write!(f, "el período {period} no cabe en una jornada de {span}")
            }
            TemplateError::PauseDoesNotFit {
                kind,
                duration,
                remaining,
            } => {
                write!(
                    f,
                    "la pausa {kind} de {duration} no cabe; quedan {remaining} de jornada"
                )
            }
            TemplateError::PauseWindowMissed {
                kind,
                earliest,
                latest,
            } => {
                write!(
                    f,
                    "la pausa {kind} debe iniciar entre {earliest} y {latest}"
                )
            }
            TemplateError::MissingLunch => f.write_str("la jornada requiere un almuerzo"),
            TemplateError::MultipleLunchPauses => {
                f.write_str("solo puede haber un almuerzo en la plantilla")
            }
        }
    }
}

impl std::error::Error for TemplateError {}
