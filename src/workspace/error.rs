use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceError {
    NotFound(String),
    Conflict { expected: u64, current: u64 },
    Storage(String),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "workspace no encontrado: '{id}'"),
            Self::Conflict { expected, current } => write!(
                f,
                "conflicto de versión del workspace: se esperaba la revisión {expected} pero la actual es {current}"
            ),
            Self::Storage(message) => write!(f, "error de almacenamiento: {message}"),
        }
    }
}

impl std::error::Error for WorkspaceError {}
