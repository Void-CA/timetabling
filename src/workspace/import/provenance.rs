use crate::workspace::provenance::{ConfidenceLevel, DataSource, DataSourceKind, ProvenanceRecord};

use super::options::ImportOptions;

pub(crate) fn import_record(options: &ImportOptions) -> ProvenanceRecord {
    let reference = options
        .source_reference
        .clone()
        .unwrap_or_else(|| format!("importación {}", options.target.as_str()));
    ProvenanceRecord {
        source: DataSource {
            kind: DataSourceKind::InstitutionalDocument,
            reference: Some(reference),
        },
        confidence: ConfidenceLevel::High,
        note: Some(format!(
            "Importado desde tabla '{}'.",
            options.target.as_str()
        )),
    }
}
