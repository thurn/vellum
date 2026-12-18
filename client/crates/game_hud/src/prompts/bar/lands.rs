//! The buttons that open a lands' row on the phone. The phone draws lands too small to press
//! (`Layout::too_small_to_press`), so when the open decision can take a card in a lands' row,
//! the bar offers a button for each side whose row holds one ("Lands", "Their Lands"). It opens the row's viewer, where a press on a card does what a press on
//! it on the table does. Arena has no such button ("A land chosen on the phone" under "Not seen
//! in Arena" in `docs/ui-conventions.md`).

use vellum_messages::Msg;
use vellum_protocol::prompt::PromptView;
use vellum_protocol::protocol::{RowName, Side};
use vellum_protocol::script::{Mark, Subject};

use super::Message;
use crate::hud::HudIn;
use kit_ui::element::Element;
use kit_ui::widgets::button;

/// Each side whose lands' row holds a card `prompt` marks for the player to take or put back,
/// with its button's words. None on a layout that draws lands large enough to press: one whose
/// profile does not divide the window into bands, as the desktop's does not.
pub(in crate::prompts) fn offers(prompt: &PromptView, input: &HudIn) -> Vec<(Side, String)> {
    let Some(view) = input.view else {
        return Vec::new();
    };
    if input.profile.data().table.bands.is_none() {
        return Vec::new();
    }
    let marked: Vec<_> = (prompt.marks.iter())
        .filter(|marked| answers(marked.mark))
        .filter_map(|marked| match marked.on {
            Subject::Object { slot } => Some(slot),
            _ => None,
        })
        .collect();
    if marked.is_empty() {
        return Vec::new();
    }
    input
        .sides()
        .filter(|&side| {
            let lands = game_table::table::row_slots(view, side, RowName::Lands);
            lands.iter().any(|slot| marked.contains(slot))
        })
        .map(|side| {
            let label = if side == Side::YOU {
                Msg::hud_viewer_lands_button()
            } else {
                Msg::hud_viewer_their_lands_button()
            };
            (side, input.words.format(&label))
        })
        .collect()
}

/// Whether a card wearing `mark` is one a press can answer the decision with: one it may take,
/// one already taken, or a target already chosen.
const fn answers(mark: Mark) -> bool {
    matches!(
        mark,
        Mark::Eligible | Mark::Selected | Mark::FriendlyTarget | Mark::HostileTarget
    )
}

/// The button that opens `side`'s lands' row.
pub(super) fn button_for((side, label): &(Side, String)) -> Element {
    button(label).on_press(Message::ViewLands(*side))
}
