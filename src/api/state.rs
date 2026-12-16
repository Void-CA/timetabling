use crate::workspace::WorkspaceService;

#[derive(Clone, Default)]
pub(crate) struct ApiState {
    pub(crate) workspaces: WorkspaceService,
}
