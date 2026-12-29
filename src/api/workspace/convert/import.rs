use crate::workspace::ImportIssue;

use crate::api::workspace::dto::ImportIssueResponse;

pub(crate) fn import_issue_to_dto(issue: &ImportIssue) -> ImportIssueResponse {
    ImportIssueResponse {
        row: issue.row,
        column: issue.column.clone(),
        message: issue.message.clone(),
    }
}
