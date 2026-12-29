use std::collections::BTreeMap;

use crate::workspace::{ConfidenceLevel, DataSourceKind, ProvenanceRecord, ProvenanceRegistry};

use crate::api::workspace::dto::{DataSourceResponse, ProvenanceRecordResponse};

pub(crate) fn provenance_to_dto(
    registry: &ProvenanceRegistry,
) -> BTreeMap<String, ProvenanceRecordResponse> {
    registry
        .entries()
        .map(|(key, record)| (key.to_string(), provenance_record_to_dto(record)))
        .collect()
}

fn provenance_record_to_dto(record: &ProvenanceRecord) -> ProvenanceRecordResponse {
    let source_kind = match record.source.kind {
        DataSourceKind::InstitutionalDocument => "institutionalDocument",
        DataSourceKind::Observation => "observation",
        DataSourceKind::Inference => "inference",
        DataSourceKind::Assumption => "assumption",
    };
    let confidence = match record.confidence {
        ConfidenceLevel::Low => "low",
        ConfidenceLevel::Medium => "medium",
        ConfidenceLevel::High => "high",
    };

    ProvenanceRecordResponse {
        source: DataSourceResponse {
            kind: source_kind.to_string(),
            reference: record.source.reference.clone(),
        },
        confidence: confidence.to_string(),
        note: record.note.clone(),
    }
}
