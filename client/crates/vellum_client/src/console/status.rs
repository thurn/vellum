//! What the frame thread tells the console service about the client, for `status` and
//! `background list`.

use kit_base::table_scene::TableScene;

use super::{ConsoleContext, ConsoleService};

/// Lightweight client-side metadata updated by the frame thread and read by `status`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClientStatus {
    /// Current UI screen name (for example `"start"` or `"game"`).
    pub screen: String,
    /// Recovery mode reason, if the app started in recovery mode.
    pub recovery_reason: Option<String>,
    /// The gameplay background shown now and the one drawn for the game.
    pub table_scene: TableSceneStatus,
}

/// The gameplay background the client shows and the one it drew for the game, which differ
/// after the console's `background <name>`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TableSceneStatus {
    pub active: TableScene,
    pub drawn: TableScene,
}

impl ConsoleService {
    /// Updates the gameplay backgrounds reported by `background list`.
    pub fn set_table_scene(&self, status: TableSceneStatus) {
        self.client_status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .table_scene = status;
    }
}

impl ConsoleContext {
    /// Reports `chosen`, or with `None` the drawn background, as shown, before the frame thread
    /// next reports what the client shows, so that a `background list` right after a change
    /// already lists it. Returns the background now reported as shown.
    pub(super) fn set_active_table_scene(&self, chosen: Option<TableScene>) -> TableScene {
        let mut status = self
            .client_status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let scenes = &mut status.table_scene;
        scenes.active = chosen.unwrap_or(scenes.drawn);
        scenes.active
    }
}
