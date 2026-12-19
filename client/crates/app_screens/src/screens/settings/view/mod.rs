//! The Settings card and what other screens share from it: the gear at the game's top right, the
//! credits that About lists, and how a binding is written. `menu` builds the card itself, the
//! same one on the main menu and over a game. The game's own actions are on the game menu
//! (`screens::game_menu`).

mod gameplay;
mod graphics;
mod input;
mod menu;

pub use input::describe_binding;

use super::Inputs;
use game_table::words::Words;
use kit_base::tokens::size;
use kit_scene::SizeClass;
use kit_ui::element::{Action, Element, column};
use kit_ui::widgets::{icon_button, icons};
use vellum_messages::Msg;

include!(concat!(env!("OUT_DIR"), "/credits.rs"));

/// How far the gear stands from the window's top and right edges, in logical points.
pub const GEAR_INSET: f32 = size::SETTINGS_GEAR_INSET;

/// The column the client shows at the game screen's top right (UI Conventions, "Chrome"): the
/// gear that opens the game menu, the bug button under it when `bug`, and undo under that when
/// `undo` holds the press it sends, with no gap kept for a button left out. This is the web's `Corner` and `UndoButton`
/// (`ui/src/game/Corner.tsx`). The web hides its bug button while the report is open.
#[must_use]
pub fn corner(words: &Words, bug: bool, undo: Option<Action>) -> Element {
    // Clear, as `element::holder` is: a float's top element is otherwise drawn on a panel.
    column()
        .name("corner")
        .background([0; 4])
        .border(([0; 4], 0.0))
        .gap(size::CORNER_GAP)
        .child(
            icon_button(icons::GEAR, &words.format(&Msg::screen_menu()))
                .on_press(crate::screens::game_menu::Message::Open),
        )
        .children(bug.then(|| {
            icon_button(icons::BUG, &words.format(&Msg::screen_report_bug()))
                .on_press(crate::screens::bug_report::Message::Open)
        }))
        .children(undo.map(|press| {
            let mut button = icon_button(icons::UNDO, &words.format(&Msg::screen_undo()));
            button.press = Some(press);
            button
        }))
}

/// Whether the window is compact, which changes the card's layout.
fn compact(input: &Inputs) -> bool {
    input.layout.size_class == SizeClass::Compact
}

/// Whether the host is a phone or tablet (or the window is phone-sized), where the operating
/// system decides the window, the frame rate and muting in the background, so Settings leaves
/// out those rows. An iPad is `Regular` in size but has no window to resize.
fn operating_system_decides(input: &Inputs) -> bool {
    input.handheld || compact(input)
}

/// What the flat layer shows for Settings: the card, on the main menu and over a game alike.
#[must_use]
pub(super) fn settings(state: &super::State, input: &Inputs) -> Element {
    menu::view(state, input)
}
