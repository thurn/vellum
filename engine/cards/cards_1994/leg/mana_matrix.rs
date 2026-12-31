// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Matrix {6}
//! Artifact
//!
//! Instant and enchantment spells you cast cost {2} less to cast.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaMatrix
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::INSTANT.union(Types::ENCHANTMENT)),
        SpellCost::Less(2),
    ))])
    .card();
