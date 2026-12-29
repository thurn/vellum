//! The lines of the special actions that are no keyword (CR 116.2).

use super::{Ability, mana_text};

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
