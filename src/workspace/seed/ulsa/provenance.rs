use crate::institution::model::Institution;
use crate::workspace::provenance::{ProvenanceKey, ProvenanceRecord, ProvenanceRegistry};

pub(super) fn seed_provenance(institution: &Institution) -> ProvenanceRegistry {
    let mut registry = ProvenanceRegistry::new();
    let entity_record = ProvenanceRecord::assumption(
        "seed ULSA de ejemplo",
        Some("Dato de ejemplo para exploración; no es un inventario institucional confirmado."),
    );

    registry.insert(
        ProvenanceKey::parameter("calendar.pattern"),
        ProvenanceRecord::assumption(
            "escenario base de ejemplo 08:00–16:40",
            Some(
                "La referencia 08:10–17:00 se documenta como escenario alternativo; no se infiere equivalencia.",
            ),
        ),
    );
    for path in [
        "calendar.excluded_weekdays",
        "calendar.reserved",
        "session_policy",
        "load_policy",
        "plan",
    ] {
        registry.insert(ProvenanceKey::parameter(path), entity_record.clone());
    }

    for area in &institution.areas {
        registry.insert(
            ProvenanceKey::entity("area", &area.id),
            entity_record.clone(),
        );
    }
    for subject in &institution.subjects {
        registry.insert(
            ProvenanceKey::entity("subject", &subject.id),
            entity_record.clone(),
        );
    }
    for cohort in &institution.cohorts {
        registry.insert(
            ProvenanceKey::entity("cohort", &cohort.id),
            entity_record.clone(),
        );
    }
    for group in &institution.student_groups {
        registry.insert(
            ProvenanceKey::entity("student_group", &group.id),
            entity_record.clone(),
        );
    }
    for space in &institution.spaces {
        registry.insert(
            ProvenanceKey::entity("space", &space.id),
            entity_record.clone(),
        );
    }
    for teacher in &institution.teachers {
        registry.insert(
            ProvenanceKey::entity("teacher", &teacher.id),
            entity_record.clone(),
        );
    }
    for section in &institution.sections {
        registry.insert(
            ProvenanceKey::entity("section", &section.id),
            entity_record.clone(),
        );
    }

    registry
}
