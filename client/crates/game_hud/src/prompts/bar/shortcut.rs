//! The "Shortcut" button: at a priority that offers loops of the viewer's cards to repeat for
//! them (`DecisionView::shortcuts`), one button beside the button that passes opens the
//! Propose Shortcut modal (`proposal`), which lists every offer. Arena has no shortcut, so the
//! button is one of the bar's ordinary buttons ("Shortcut" under "Not seen in Arena" in
//! `docs/ui-conventions.md`). A player who wants none presses nothing, and the button comes
//! back at the next priority that offers a shortcut.

use vellum_messages::Msg;
use vellum_protocol::prompt::{PromptView, Purpose};
use vellum_protocol::protocol::Status;

use super::Message;
use crate::hud::HudIn;
use crate::prompts::router::ShortcutMessage;
use kit_base::tokens::size;
use kit_ui::element::Element;
use kit_ui::widgets::{button, dock_sized};

/// The words of the "Shortcut" button, if `prompt` is the open decision's priority and it
/// offers a shortcut.
pub(in crate::prompts) fn label(prompt: &PromptView, input: &HudIn) -> Option<String> {
    let Some(Status::Deciding { decision }) = input.view.map(|view| &view.status) else {
        return None;
    };
    (prompt.is(Purpose::Priority) && !decision.shortcuts.is_empty())
        .then(|| input.words.format(&Msg::hud_shortcut()))
}

/// The button that opens the Propose Shortcut modal.
pub(super) fn button_for(label: &str) -> Element {
    button(label).on_press(Message::Shortcut(ShortcutMessage::Open))
}

/// The button that opens the Propose Shortcut modal, sized as the desktop dock's buttons are.
/// It keeps the dock's standard width and shrinks its words to fit (`Style::fit`) in a
/// language whose word is long, instead of widening the dock: the dock grows to the left, and
/// a wider dock once stood over the right end of the hand, whose cards the priority lets the
/// player play.
pub(super) fn docked(label: &str) -> Element {
    dock_sized(button_for(label)).max_width(size::BUTTON_WIDTH)
}
