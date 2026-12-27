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
    let sides = shown_rows(prompt, input)?;
    let slot = place(prompt, input)?;
    let gap = space::S;
    let labels: Vec<String> = sides
        .iter()
        .map(|side| {
            input.words.format(&if *side == Side::YOU {
                Msg::hud_viewer_lands()
            } else {
                Msg::hud_viewer_opponent_lands(Msg::hud_notices_opponent())
            })
        })
        .collect();
    let checks = &input.profile.data().checks;
    let widths = widths(&labels, slot.width, gap, checks.target_points);
    let shared = labels.len() > 1;
    let mut group = row().name("lands buttons").gap(gap).children(
        (sides.into_iter().zip(&labels).zip(widths)).map(|((side, label), width)| {
            let widget = button(label).on_press(Message::ViewLands(side));
            let mut widget = fitted(widget, width, slot.height, input);
            if let (true, Some(least)) = (shared, checks.text_points) {
                // "Opponent's" fits its part of the slot only at the profile's least type
                // size, so a larger text size does not enlarge it.
                widget.style.text.size = least / input.font_scale.max(1.0);
                widget.style.padding = [0.0, space::S, 0.0, space::S];
            }
            widget
        }),
    );
    group.anchor = Some(Anchor::Point(Vec2::new(slot.x, slot.y), Vec2::ZERO));
    group.layer_depth = LayerDepth::AboveCards;
    Some(group)
}

/// The widths of buttons showing `labels` that share `room` with `gap` between them. A label
/// wraps between words, so each button takes a part in proportion to its label's longest word,
/// and at least `least`, the size of a touch target.
fn widths(labels: &[String], room: f32, gap: f32, least: f32) -> Vec<f32> {
    let longest = |label: &String| {
        (label.split_whitespace())
            .map(|word| word.chars().count())
            .max()
            .unwrap_or(0) as f32
    };
    let free = room - gap * (labels.len() as f32 - 1.0);
    let spare = free - least * labels.len() as f32;
    let total: f32 = labels.iter().map(longest).sum();
    let over: Vec<f32> = (labels.iter())
        .map(|label| (free * longest(label) / total.max(1.0) - least).max(0.0))
        .collect();
    let wanted: f32 = over.iter().sum();
    over.into_iter()
        .map(|over| least + spare * over / wanted.max(f32::EPSILON))
        .collect()
}

/// The rows whose buttons stand in the chooser toggle's slot, if any do.
fn shown_rows(prompt: &PromptView, input: &HudIn<'_>) -> Option<Vec<Side>> {
    if has_browser(prompt) || input.profile.bands().is_none() {
        return None;
    }
    let sides = marked_rows(prompt, input.view?);
    (!sides.is_empty()).then_some(sides)
}

/// Whether a lands row's button stands in the chooser toggle's slot while `prompt` is open, so
/// that the opponents' badges keep clear of it as they do of the toggle.
pub(crate) fn stands_in_toggle_slot(prompt: &PromptView, input: &HudIn<'_>) -> bool {
    shown_rows(prompt, input).is_some()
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
