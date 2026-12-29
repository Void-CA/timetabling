use crate::workspace::generation::ProjectedChange;
use crate::workspace::model::Workspace;

use super::options::ImportIssue;
use super::target::ImportTarget;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOutcome {
    pub target: ImportTarget,
    pub changes: Vec<ProjectedChange>,
    pub warnings: Vec<String>,
    pub errors: Vec<ImportIssue>,
    pub workspace: Workspace,
}

impl ImportOutcome {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}
