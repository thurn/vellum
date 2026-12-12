//! Manual table forms and saved tables on the Multiplayer page.

use game_table::words::Words;
use vellum_messages::Msg;
use vellum_protocol::ipc::SavedTable;

/// The name of the host or join form's name field.
pub const NAME: &str = "table name";

/// The name of the join form's invite code field.
pub const INVITE: &str = "invite code";

/// The default failure message when the session supplies no reason.
#[must_use]
pub fn could_not_open(words: &Words) -> String {
    words.format(&Msg::table_entry_could_not_open())
}

impl TableEntries {
    /// No form open, no saved tables and no error, as the start screen first opens.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mode: None,
            local_only: false,
            saved: Vec::new(),
            saved_error: None,
            error: None,
            asked: false,
        }
    }
}

/// The selected manual table form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryMode {
    Host,
    Join,
}

/// The lobby keeps these values while the player visits another page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableEntries {
    /// The current form, if any.
    pub mode: Option<EntryMode>,
    /// Whether the host form uses a localhost invite.
    pub local_only: bool,
    /// The tables that can be resumed, the last joined table first.
    pub saved: Vec<SavedTable>,
    /// Why the session could not read the saved tables.
    pub saved_error: Option<String>,
    /// Why the last table did not open, which the screen shows until the next attempt.
    pub error: Option<String>,
    /// Whether the saved tables have been asked for since the start screen last opened.
    pub asked: bool,
}

/// The command whose desktop binding opens the host form in Multiplayer.
pub const HOST: &str = "lobby.host";
