// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Anarchomancer {R}{G}
//! Creature — Goblin Shaman, 2/2
//!
//! Each spell you cast that's red or green costs {1} less to cast.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinAnarchomancer
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::RED.union(Colors::GREEN)),
        SpellCost::Less(1),
    ))])
    .card();
