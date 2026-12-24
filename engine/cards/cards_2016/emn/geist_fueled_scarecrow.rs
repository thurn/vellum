// Generated from the card store by `just card header`: notes go below the end marker.
//! Geist-Fueled Scarecrow {4}
//! Artifact Creature — Scarecrow, 4/4
//!
//! Creature spells you cast cost {1} more to cast.
// End of the generated card header.
// Provisional (unread 599347ea32c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeistFueledScarecrow
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::CREATURE),
        SpellCost::More(1),
    ))])
    .card();
