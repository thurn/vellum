//! The buttons that open a lands row's viewer while the open prompt marks a land in it, on a
//! layout that draws lands too small to press (the phone's banded table). Its lands rows draw
//! lands under the touch target and give them no target of their own
//! (`Table::too_small_to_press`), so the viewer, which draws them full size, is where a land is
//! picked. They stand in the chooser toggle's slot, which a prompt with no card browser leaves
//! free.

use glam::Vec2;
use kit_base::tokens::space;
use kit_ui::element::{Anchor, Element, LayerDepth, row};
use kit_ui::widgets::button;
use vellum_messages::Msg;
use vellum_protocol::PlayerView;
use vellum_protocol::prompt::PromptView;
use vellum_protocol::protocol::{ObjectId, RowName, Side};
use vellum_protocol::script::{Mark, Subject};

use super::Message;
use super::browser::{fitted, place};
use crate::hud::HudIn;
use crate::prompts::has_browser;

/// One button for each lands row the prompt marks a land in, the viewer's own first.
pub(super) fn buttons(prompt: &PromptView, input: &HudIn<'_>) -> Option<Element> {
    let sides = sides(prompt, input)?;
    let (slot, y, height) = place(input)?;
    let gap = space::S;
    let count = sides.len() as f32;
    let width = (slot.width - gap * (count - 1.0)) / count;
    let mut group = row()
        .name("lands buttons")
        .gap(gap)
        .children(sides.into_iter().map(|side| {
            let label = if side == Side::YOU {
                Msg::hud_viewer_lands()
            } else {
                Msg::hud_viewer_opponent_lands(Msg::hud_notices_opponent())
            };
            let widget = button(&input.words.format(&label)).on_press(Message::ViewLands(side));
            fitted(widget, width, height, input)
        }));
    group.anchor = Some(Anchor::Point(Vec2::new(slot.x, y), Vec2::ZERO));
    group.layer_depth = LayerDepth::AboveCards;
    Some(group)
}

/// Whether the buttons stand in the chooser toggle's slot under `prompt`, so that what else
/// stands there (the opponent's badges) moves clear of them.
#[must_use]
pub(crate) fn shown(prompt: &PromptView, input: &HudIn<'_>) -> bool {
    sides(prompt, input).is_some()
}

/// The sides that get a button, or none when no button stands: a prompt with a card browser
/// keeps the slot for its toggle, and only a banded layout draws lands too small to press.
fn sides(prompt: &PromptView, input: &HudIn<'_>) -> Option<Vec<Side>> {
    if has_browser(prompt) || input.profile.bands().is_none() {
        return None;
    }
    Some(marked_rows(prompt, input.view?)).filter(|sides| !sides.is_empty())
}

/// The sides whose lands row holds a land the prompt marks for the player to pick or target,
/// the viewer's first.
fn marked_rows(prompt: &PromptView, view: &PlayerView) -> Vec<Side> {
    let mut sides: Vec<Side> = Vec::new();
    for marked in &prompt.marks {
        let answers = matches!(
            marked.mark,
            Mark::Eligible | Mark::Selected | Mark::FriendlyTarget | Mark::HostileTarget
        );
        if let (true, Subject::Object { slot }) = (answers, marked.on)
            && let Some(side) = land_row_side(view, slot)
            && !sides.contains(&side)
        {
            sides.push(side);
        }
    }
    sides.sort_by_key(|side| *side != Side::YOU);
    sides
}

/// The side whose lands row the permanent in `slot` stands in, if it stands in one.
fn land_row_side(view: &PlayerView, slot: ObjectId) -> Option<Side> {
    let object = view.objects.iter().find(|object| object.slot == slot)?;
    let side = object.controller;
    game_table::table::row_slots(view, side, RowName::Lands)
        .contains(&slot)
        .then_some(side)
}
