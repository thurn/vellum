//! What is paid, if anything, for a card that an effect permits a player to cast.

use super::words::mana_text;
use crate::effect::CastTerms;

/// What a permission has its player do rather than pay the mana cost (see CR 118.9), after
/// "you may cast it", of one card or of `several`: "you may play them this turn without paying
/// their mana costs", "by paying {2} rather than its mana cost" as airbend's reminder means,
/// "by waterbending {X} rather than paying its mana cost, where X is its mana value".
pub(super) fn instead_of_mana_cost(terms: CastTerms, several: bool) -> String {
    if let Some(cost) = terms.instead {
        format!(" by paying {} rather than its mana cost", mana_text(cost))
    } else if terms.waterbends_mana_value {
        " by waterbending {X} rather than paying its mana cost, where X is its mana value"
            .to_owned()
    } else if !terms.free {
        String::new()
    } else if several {
        " without paying their mana costs".to_owned()
    } else {
        " without paying its mana cost".to_owned()
    }
}
