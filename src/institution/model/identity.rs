use crate::institution::error::ModelError;

pub(super) fn non_empty_id(
    entity: &'static str,
    id: impl Into<String>,
) -> Result<String, ModelError> {
    let id = id.into();

    if id.trim().is_empty() {
        return Err(ModelError::EmptyId { entity });
    }

    Ok(id)
}

pub(super) fn non_empty_name(
    entity: &'static str,
    id: &str,
    name: impl Into<String>,
) -> Result<String, ModelError> {
    let name = name.into();

    if name.trim().is_empty() {
        return Err(ModelError::EmptyName {
            entity,
            id: id.to_string(),
        });
    }

    Ok(name)
}
