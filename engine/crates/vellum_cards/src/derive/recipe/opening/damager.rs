//! The creature of player 0's that deals the combat damage a casting cost asks about.

use vellum_card::{CardDef, CostKeyword, Filter, Types, Words};
use vellum_scenario::P0;

use super::CombatAction;
use crate::derive::position::partners;
use crate::props;

/// Whether `action` casts `def` for its prowl cost.
fn prowls(def: &CardDef, action: CombatAction) -> bool {
    let CombatAction::CastWith(index) = action else {
        return false;
    };
    (def.front().casting.get(usize::from(index)))
        .is_some_and(|option| option.cost_keyword() == Some(CostKeyword::Prowl))
}

/// What the opening is called.
pub(super) fn label(def: &CardDef, action: CombatAction) -> &'static str {
    if prowls(def, action) {
        "cast after combat with a creature that shares a type with it"
    } else {
        "cast after combat with an Assassin"
    }
}

/// The creature that attacks: for prowl one that shares a creature type with the card, and for
/// freerunning an Assassin. `None` when no implemented creature shares a type.
pub(super) fn card(def: &'static CardDef, action: CombatAction) -> Option<&'static str> {
    if !prowls(def, action) {
        return Some(props::FLASH_CREATURE.card);
    }
    let types: Vec<Filter> = (def.front().subtypes.read(&Words::NONE).iter())
        .filter(|subtype| subtype.card_type().intersects(Types::CREATURE))
        .map(Filter::Subtype)
        .collect();
    let shares = Filter::AnyOf(Vec::leak(types));
    partners::attacker(def, P0, shares, &|_| false).map(|permanent| permanent.card)
}
