// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethersquall Ancient {5}{U}{U}
//! Creature — Leviathan, 6/6
//!
//! Flying
//! At the beginning of your upkeep, you get {E}{E}{E} (three energy counters).
//! Pay eight {E}: Return all other creatures to their owners' hands. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethersquallAncient
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            8,
        )]))
        .as_a_sorcery()
        .effect(&return_to_hand(Objects::Other(&permanents(Filter::Types(
            Types::CREATURE,
        ))))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
