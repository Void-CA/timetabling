use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceError {
    NotFound(String),
    Storage(String),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "workspace no encontrado: '{id}'"),
            Self::Storage(message) => write!(f, "error de almacenamiento: {message}"),
        }
    }
}

impl std::error::Error for WorkspaceError {}
