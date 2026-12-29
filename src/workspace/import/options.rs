use super::target::ImportTarget;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportIssue {
    pub row: Option<usize>,
    pub column: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOptions {
    pub target: ImportTarget,
    pub format: String,
    pub content: String,
    pub source_reference: Option<String>,
}

impl ImportOptions {
    pub fn new(
        target: ImportTarget,
        format: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            target,
            format: format.into(),
            content: content.into(),
            source_reference: None,
        }
    }

    pub fn with_source_reference(mut self, reference: impl Into<String>) -> Self {
        self.source_reference = Some(reference.into());
        self
    }
}
