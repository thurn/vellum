// Generated from the card store by `just card header`: notes go below the end marker.
//! Chill {1}{U}
//! Enchantment
//!
//! Red spells cost {2} more to cast.
// End of the generated card header.
// Provisional (unread 76d9471a2071, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chill
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Colors(Colors::RED),
        SpellCost::More(2),
    ))])
    .card();
