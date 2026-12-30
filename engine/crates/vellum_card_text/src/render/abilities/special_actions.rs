//! The lines of the special actions that are no keyword (CR 116.2).

use super::{Ability, Ctx, mana_text};
use crate::render::words::uncapitalized;

/// "Any player may pay {2} for that player to ignore this effect until end of turn." (CR 116.2d),
/// or "You may discard this card any time you could cast an instant." (CR 116.2e).
pub(super) fn special_action_line(ability: &Ability) -> Option<String> {
    if ability.is_discard_as_special_action() {
        return Some("You may discard this card any time you could cast an instant.".to_owned());
    }
    ability.is_special_action_of_a_permanent().then(|| {
        format!(
            "Any player may pay {} for that player to ignore this effect until end of turn.",
            mana_text(ability.cost().mana)
        )
    })
}

impl Ctx {
    /// A special action that ignores the effect of its permanent, which only one player may take:
    /// "Its controller may exile three cards from their graveyard for that player to ignore this
    /// effect until end of turn." or "That player may sacrifice a permanent of their choice for that
    /// player to ignore this effect until end of turn." (see CR 116.2d).
    pub(super) fn ignoring_line(&mut self, ability: &Ability) -> Option<String> {
        let (who, choice) = if ability.is_pay_to_ignore_as_enchanted() {
            // A sacrifice is of a permanent the payer chooses, and the text says whose it is.
            if ability.cost().parts() == [crate::CostPart::sacrifice(crate::Filter::Any)] {
                ("That creature's controller", " of their choice")
            } else {
                ("Its controller", "")
            }
        } else if ability.is_sacrifice_to_ignore() {
            ("That player", " of their choice")
        } else {
            return None;
        };
        // "Their" graveyard is the paying player's, where a cost before a colon says "your".
        let cost = self.cost_text(ability.cost()).replace("your", "their");
        Some(format!(
            "{who} may {}{choice} for that player to ignore this effect until end of turn.",
            uncapitalized(&cost)
        ))
    }
}
