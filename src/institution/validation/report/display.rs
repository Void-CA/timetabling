use std::fmt;

use super::model::ValidationReport;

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
