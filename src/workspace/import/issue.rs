use super::options::ImportIssue;

pub(crate) fn model_issue(error: crate::institution::ModelError) -> ImportIssue {
    ImportIssue {
        row: None,
        column: None,
        message: error.to_string(),
    }
}
