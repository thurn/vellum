//! The title and remaining amount shown for a prompt.

use game_table::words::Words;
use vellum_messages::Msg;
use vellum_protocol::prompt::{PromptView, ShapeBody};
use vellum_protocol::script::Arrow;

use crate::hud::HudIn;

/// A touch has no aiming arrow to follow. Name the attacker while the player chooses
/// its defender, including a creature that enters attacking. Several can aim together.
pub(super) fn attack_target(input: &HudIn) -> Option<Msg> {
    let ShapeBody::Declare {
        arrow: Arrow::Attack,
        aiming,
        ..
    } = &input.prompt?.body
    else {
        return None;
    };
    if aiming.is_empty() {
        return None;
    }
    if let [slot] = aiming.as_slice()
        && let Some(view) = input.view
        && let Some(card) = view.objects.iter().find(|card| card.slot == *slot)
        && let Some(name) = card.name.as_deref()
    {
        let name = if card.token {
            name.strip_suffix(" Token").unwrap_or(name)
        } else {
            name
        };
        return Some(Msg::prompt_attack_aim_for(name));
    }
    Some(Msg::prompt_attack_aim())
}

/// The prompt title with the side and any remaining amount the bar displays.
#[must_use]
pub fn title(prompt: &PromptView, words: &Words, acting_for: bool) -> String {
    let title = words.format(&prompt.title);
    // A combat effect can give this player another player's blocks. The cards and
    // their lines show whose creatures are blocking, using the usual block prompt.
    let block = matches!(
        prompt.body,
        ShapeBody::Declare {
            arrow: Arrow::Block,
            ..
        }
    );
    let asks = match (acting_for && !block, title.is_empty()) {
        (false, _) => title,
        (true, true) => words.format(&Msg::hud_for_opponent()),
        (true, false) => words.format(&Msg::hud_for_opponent_asks(prompt.title.clone())),
    };
    match &prompt.body {
        ShapeBody::Pay { cost, left } if super::super::pay::shows_remaining(prompt, cost, left) => {
            format!("{asks} ({})", words.format(left))
        }
        ShapeBody::Divide { left, .. } => format!("{asks} ({left})"),
        _ => asks,
    }
}
