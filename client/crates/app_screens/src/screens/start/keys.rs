//! The start screen's keyboard shortcuts, as its registry entry declares them. The menu reads
//! them for the Developer Tools directory: G opens the gallery and T opens the testing screen in
//! a tools build of the app, which lists the recordings. The menu's own bindings handle
//! confirmation and Back.

use kit_scene::Shortcut;
use kit_ui::element::Action;
use vellum_messages::MessageId;

use super::Message;
use crate::screens::Screen;

/// The shortcuts, in the order `press` reads their indexes.
pub const SHORTCUTS: [Shortcut; 4] = [
    Shortcut::action_said("start_play", MessageId::ScreenPlay),
    Shortcut::action_said("start_gallery", MessageId::ScreenGallery),
    Shortcut::action_said("start_testing", MessageId::ScreenTesting),
    Shortcut::action_said("start_back", MessageId::ScreenBack),
];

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
