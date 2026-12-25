// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Electromancer {U}{R}
//! Creature — Goblin Wizard, 2/2
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 628f0a8aa533, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinElectromancer
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        SpellCost::Less(1),
    ))])
    .card();
