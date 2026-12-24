// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Melee {4}{U}
//! Enchantment
//!
//! Instant and sorcery spells cost {2} less to cast.
// End of the generated card header.
// Provisional (unread c5abf0a6f956, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneMelee
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        SpellCost::Less(2),
    ))])
    .card();
