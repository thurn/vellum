//! Preserve the existing bindings. Navigation handles Play and Back,
//! while the directory and Multiplayer own their local shortcuts.

use game_manual::screens::table_entries::{EntryMode, HOST};
use kit_scene::{Keys, Shortcut};
use kit_ui::element::Action;
use vellum_messages::MessageId;

use super::Message;
use super::menu::{MenuAction, Page};
use crate::screens::Screen;

/// The shortcuts, in the order `press` reads their indexes.
pub const SHORTCUTS: [Shortcut; 5] = [
    Shortcut::action_said("start_play", MessageId::ScreenPlay),
    Shortcut::action_said("start_gallery", MessageId::ScreenGallery),
    Shortcut::action_said("start_testing", MessageId::ScreenTesting),
    Shortcut::command_said(HOST, MessageId::ScreenHostATable),
    Shortcut::action_said("start_back", MessageId::ScreenBack),
];

/// Only Multiplayer accepts the command to host a game.
#[must_use]
pub fn press(index: usize, page: Page, compact: bool) -> Option<Action> {
    (page == Page::Multiplayer
        && can_host(compact)
        && matches!(SHORTCUTS.get(index)?.keys, Keys::Command(HOST)))
    .then(|| {
        Action::new(Message::Menu(MenuAction::Visit(Page::TableForm(
            EntryMode::Host,
        ))))
    })
}

/// A tablet can have room for a desktop column even though it cannot host.
pub(super) const fn can_host(compact: bool) -> bool {
    !compact && !cfg!(any(target_os = "android", target_os = "ios"))
}

/// Only these two start shortcuts belong in the Developer Tools directory.
/// The menu handles confirmation and Back through its navigation bindings.
#[must_use]
pub fn tool_press(id: &str, has_recordings: bool) -> Option<Action> {
    let screen = match id {
        "start_gallery" => Screen::Gallery,
        "start_testing" if has_recordings => Screen::Testing,
        _ => return None,
    };
    Some(Action::new(Message::Open(screen)))
}
