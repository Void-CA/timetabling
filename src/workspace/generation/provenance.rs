use crate::workspace::provenance::{ConfidenceLevel, DataSource, DataSourceKind, ProvenanceRecord};

pub(crate) fn generated_record(reference: &str, note: impl Into<String>) -> ProvenanceRecord {
    ProvenanceRecord {
        source: DataSource {
            kind: DataSourceKind::Inference,
            reference: Some(reference.to_string()),
        },
        confidence: ConfidenceLevel::High,
        note: Some(note.into()),
    }
}
