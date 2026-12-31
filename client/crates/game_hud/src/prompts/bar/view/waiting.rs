//! The disabled turn button shown while another player acts with no prompt open.

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_ui::element::{Anchor, Element, holder};
use kit_ui::widgets::button;
use vellum_messages::Msg;
use vellum_protocol::protocol::{Side, Status};

use super::super::question::{bar_column, scale_short_dock};
use super::super::{Message, dock_sized, opponent_acts};
use super::{PromptSlots, narrow, turn_action};
use crate::hud::HudIn;
use crate::hud::placement_scene::{Group, rect};

/// The words on the turn button's place while the opponent acts, Arena's label, which the
/// web's dock shows the same way (`waitingLabel` in `ui/src/stage/PromptBar.tsx`).
pub const OPPONENTS_TURN: &str = "Opponent's Turn";

/// Before the first turn, on the viewer's turn, or with several opponents, name the player
/// whose answer is needed. On the only opponent's turn the usual turn label identifies them.
#[must_use]
pub(in crate::prompts::bar) fn waiting(input: &HudIn) -> Option<Element> {
    let view = input.view?;
    if input.prompt.is_some() {
        return None;
    }
    if matches!(view.status, Status::AwaitingResponses { .. }) {
        return Some(dock(
            input,
            &input.words.format(&Msg::hud_shortcut_waiting()),
            true,
        ));
    }
    if let Some((chooser, voter)) = view.waiting_for.zip(view.vote_for) {
        let waiting = if voter == Side::YOU {
            Msg::hud_choosing_your_vote(chooser.label())
        } else {
            Msg::hud_choosing_vote(chooser.label(), voter.label())
        };
        return Some(dock(input, &input.words.format(&waiting), false));
    }
    if let Some((payer, total)) = view.waiting_for.zip(view.joined_total) {
        let waiting = Msg::hud_paying(payer.label(), i64::from(total));
        return Some(dock(input, &input.words.format(&waiting), false));
    }
    if let Some(side) = view.waiting_for
        && (view.turn.number == 0 || view.turn.active != side || view.players.seats.len() > 2)
        && opponent_acts(view)
    {
        let waiting = Msg::hud_waiting_for(side.label());
        return Some(dock(input, &input.words.format(&waiting), false));
    }
    opponent_acts(view).then(|| dock(input, OPPONENTS_TURN, false))
}

/// The disabled button saying `words` where the turn button stands, with "Cancel" over it while
/// the viewer's shortcut proposal waits for the other players: Cancel takes the proposal back
/// ([CR 733.2a]: "A player may suggest a shortcut ... before any other player acts").
///
/// [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
fn dock(input: &HudIn, words: &str, cancel: bool) -> Element {
    let label = button(words).enabled(false);
    let cancel_words = input.words.format(&Msg::prompt_cancel());
    let cancel_button = || {
        button(&cancel_words).on_press(Message::Shortcut(
            crate::prompts::router::ShortcutMessage::CancelProposal,
        ))
    };
    let Some(slots) = PromptSlots::new(input, false) else {
        let dock = bar_column(input)
            .children(cancel.then(|| dock_sized(cancel_button())))
            .child(turn_action(dock_sized(label), None, ""));
        return scale_short_dock(dock, input.profile);
    };
    // It stands where the dock would, raised over a hand whose back row stands in the strip. Where
    // that would cover a permanent of the viewer's back row and the label is too wide for the
    // middle band beside the phase icon or stack, it narrows to the room there and shrinks its
    // words to fit.
    let wide = slots.button_width(words).max(if cancel {
        slots.button_width(&cancel_words)
    } else {
        0.0
    });
    let line = slots.middle.y + slots.middle.height / 2.0;
    let half = slots.dock.height / 2.0;
    let occupied_right = slots
        .scene
        .into_iter()
        .flat_map(|scene| scene.group(Group::Stack))
        .filter(|item| item.y < line + half && item.bottom() > line - half)
        .map(Rect::right)
        .fold(slots.middle_start(), f32::max);
    // In the middle band, the label stays within the room beside the phase icon.
    let right = slots.dock.right().min(slots.middle_end());
    let room = right - occupied_right - slots.metrics.gap;
    let middle_width = (slots.metrics.button_min_width..wide)
        .contains(&room)
        .then_some(room);
    // The waiting label can extend past the middle band if the table is empty on its left.
    let left = slots.middle_start();
    let spare = (left + wide <= right).then(|| rect(left, line - half, wide, 2.0 * half));
    let (placed, slot) = slots.dock(OPPONENTS_TURN, wide, middle_width, spare);
    // A long waiting label can reach the graveyard when it falls back to the dock.
    let dock_width =
        narrow::dock_width_beside_obstacles(&slots, slot, placed, slots.metrics.button_min_width);
    let sized = |element| {
        let mut button = slots.sized(element);
        if let Some(width) = dock_width {
            return narrow::fit_label(&slots, button, width);
        }
        button.style.width = middle_width.filter(|_| slot == 2);
        button
    };
    let mut label = sized(label);
    label.anchor = Some(Anchor::Point(
        Vec2::new(placed.right(), placed.y + placed.height / 2.0),
        Vec2::new(1.0, 0.5),
    ));
    // "Cancel" stands over the label, as far above it as the bar's stacked buttons are.
    let over = cancel.then(|| {
        let mut over = sized(cancel_button());
        over.anchor = Some(Anchor::Point(
            Vec2::new(placed.right(), placed.y - slots.metrics.gap),
            Vec2::new(1.0, 1.0),
        ));
        over
    });
    holder()
        .name(super::super::NAME)
        .children(over)
        .child(label)
}
