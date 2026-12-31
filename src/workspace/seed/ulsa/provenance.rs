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
        "max_group_size",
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
    for demand in &institution.demands {
        registry.insert(
            ProvenanceKey::entity(
                "demand",
                &format!("{}:{}:{}", demand.subject_id, demand.year, demand.shift),
            ),
            entity_record.clone(),
        );
    }
    for program in &institution.programs {
        registry.insert(
            ProvenanceKey::entity("program", &program.id),
            entity_record.clone(),
        );
    }
    for entry in &institution.curriculum {
        registry.insert(
            ProvenanceKey::entity(
                "curriculum",
                &format!("{}:{}", entry.program_id, entry.subject_id),
            ),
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
    for group in &institution.groups {
        registry.insert(
            ProvenanceKey::entity("group", &group.id),
            entity_record.clone(),
        );
    }

    registry
}
