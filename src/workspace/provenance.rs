use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Origen de un dato institucional.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DataSourceKind {
    InstitutionalDocument,
    Observation,
    Inference,
    Assumption,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSource {
    pub kind: DataSourceKind,
    #[serde(default)]
    pub reference: Option<String>,
}

impl DataSource {
    pub fn assumption(reference: impl Into<String>) -> Self {
        Self {
            kind: DataSourceKind::Assumption,
            reference: Some(reference.into()),
        }
    }
}

/// Nivel de confianza, independiente del origen del dato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConfidenceLevel {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvenanceRecord {
    pub source: DataSource,
    pub confidence: ConfidenceLevel,
    #[serde(default)]
    pub note: Option<String>,
}

impl ProvenanceRecord {
    pub fn assumption(reference: impl Into<String>, note: Option<impl Into<String>>) -> Self {
        Self {
            source: DataSource::assumption(reference),
            confidence: ConfidenceLevel::Low,
            note: note.map(Into::into),
        }
    }
}

/// Clave estable de un dato: `kind:id` para entidades o `parameter:path` para parámetros.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProvenanceKey(String);

impl ProvenanceKey {
    pub fn entity(kind: &str, id: &str) -> Self {
        Self(format!("{kind}:{id}"))
    }

    pub fn parameter(path: &str) -> Self {
        Self(format!("parameter:{path}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Metadata de procedencia asociada a un workspace, fuera de las entidades del dominio.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProvenanceRegistry {
    records: BTreeMap<String, ProvenanceRecord>,
}

impl ProvenanceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: ProvenanceKey, record: ProvenanceRecord) {
        self.records.insert(key.0, record);
    }

    pub fn remove(&mut self, key: &ProvenanceKey) -> Option<ProvenanceRecord> {
        self.records.remove(key.as_str())
    }

    pub fn get(&self, key: &ProvenanceKey) -> Option<&ProvenanceRecord> {
        self.records.get(key.as_str())
    }

    pub fn entries(&self) -> impl Iterator<Item = (&str, &ProvenanceRecord)> {
        self.records
            .iter()
            .map(|(key, record)| (key.as_str(), record))
    }

    pub fn retain(&mut self, mut predicate: impl FnMut(&str) -> bool) {
        self.records.retain(|key, _| predicate(key.as_str()));
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}
