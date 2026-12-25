// Generated from the card store by `just card header`: notes go below the end marker.
//! Squeeze {3}{U}
//! Enchantment
//!
//! Sorcery spells cost {3} more to cast.
// End of the generated card header.
// Provisional (unread 6d8ba11b72a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Squeeze
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Types(Types::SORCERY),
        SpellCost::More(3),
    ))])
    .card();
