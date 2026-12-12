//! The connected lobby keeps the overview and each detail on the same card.

mod menu;
mod summary;

use super::{Message, Page};
use crate::manual::commands::{COMMANDS, Scope};
use crate::manual::lobby::{
    DECK_NAME, DECKLIST, Lobby, STARTING_HAND_SIZE, STARTING_LIFE, hosting, own,
};
use game_table::table::Window;
use game_table::words::Words;
use kit_base::tokens::size;
use kit_scene::Shortcut;
use kit_ui::element::Element;
use kit_ui::widgets::screen::ScreenColumn;
use kit_ui::widgets::{FieldState, Fields};
use vellum_messages::{MessageId, Msg};
use vellum_protocol::ipc::{LobbyChange, LobbyView};

const DECKLIST_HEIGHT: f32 = size::LOBBY_DECKLIST_HEIGHT;

/// Inputs from the window and the layer's field editor.
#[derive(Clone, Copy)]
pub struct Inputs<'a> {
    pub window: Window,
    pub column: Option<ScreenColumn>,
    pub fields: &'a Fields,
    pub view: Option<&'a LobbyView>,
    pub words: &'a Words,
}

pub type ViewKey = (
    Window,
    Option<ScreenColumn>,
    [FieldState; 4],
    Option<LobbyView>,
);

pub(super) fn key(input: &Inputs<'_>) -> ViewKey {
    (
        input.window,
        input.column,
        [DECK_NAME, DECKLIST, STARTING_LIFE, STARTING_HAND_SIZE].map(|name| input.fields.get(name)),
        input.view.cloned(),
    )
}

pub(super) fn render(lobby: &Lobby, input: Inputs<'_>) -> Element {
    let data = LobbyIn {
        window: input.window,
        column: input.column,
        lobby,
        fields: input.fields,
        view: input.view,
        words: input.words,
    };
    menu::render(&data)
}

/// The text of `message` in the player's language.
fn say(words: &Words, message: impl Into<Msg>) -> String {
    words.format(&message.into())
}

/// The manual lobby's state and text fields for the current window.
struct LobbyIn<'a> {
    pub window: Window,
    column: Option<ScreenColumn>,
    lobby: &'a Lobby,
    view: Option<&'a LobbyView>,
    pub fields: &'a Fields,
    words: &'a Words,
}

/// The commands of `data/table-commands.json` whose keys the lobby answers (`shortcut`), as
/// its registry entry declares them.
pub const SHORTCUTS: [Shortcut; 6] = [
    Shortcut::command_said("lobby.change_deck", MessageId::ScreenShortcutChangeDeck),
    Shortcut::command_said("lobby.paste_deck", MessageId::ScreenShortcutPasteDeck),
    Shortcut::command_said("lobby.unload_deck", MessageId::ScreenShortcutUnloadDeck),
    Shortcut::command_said("lobby.sideboard", MessageId::ScreenShortcutSideboard),
    Shortcut::command_said("lobby.ready", MessageId::ScreenShortcutReady),
    Shortcut::command_said("table.leave", MessageId::ScreenShortcutLeaveTable),
];

/// Resolve a lobby shortcut against the latest seat and deck state.
/// A command that is unavailable for this seat has no action.
#[must_use]
pub fn shortcut(id: &str, view: Option<&LobbyView>) -> Option<Message> {
    let own = view.and_then(own);
    let loaded = own.is_some_and(|own| own.loaded);
    let command = COMMANDS.iter().find(|command| command.id == id)?;
    Some(match id {
        "lobby.change_deck" if command.scope == Scope::Lobby => Message::Change,
        "lobby.paste_deck" => Message::Paste,
        "lobby.unload_deck" if loaded => Message::Unload,
        "lobby.sideboard" if loaded => Message::Sideboard,
        "lobby.ready" if loaded && view.is_some_and(|view| !hosting(view)) => {
            Message::ChangeLobby(LobbyChange::Ready {
                ready: !own.is_some_and(|own| own.ready),
            })
        }
        "table.leave" => Message::Leave,
        _ => return None,
    })
}

/// The host's 'Start', enabled when the table can start, or the guest's 'Ready', enabled once
/// their deck is loaded and selected while they are ready.
fn start(view: &LobbyView, words: &Words, action: impl Fn(&str) -> Element) -> Element {
    if hosting(view) {
        return action(&say(words, Msg::screen_lobby_start()))
            .enabled(view.can_start)
            .on_press(Message::ChangeLobby(LobbyChange::Start));
    }
    let own = own(view);
    action(&say(words, Msg::screen_lobby_ready()))
        .enabled(own.is_some_and(|own| own.loaded))
        .selected(own.is_some_and(|own| own.ready))
        .on_press(Message::ChangeLobby(LobbyChange::Ready {
            ready: !own.is_some_and(|own| own.ready),
        }))
}

/// The card counts of a deck.
fn counts(main: u32, side: u32) -> Msg {
    Msg::screen_lobby_counts(main.to_string(), side.to_string())
}
