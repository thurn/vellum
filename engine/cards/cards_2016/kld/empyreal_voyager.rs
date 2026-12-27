// Generated from the card store by `just card header`: notes go below the end marker.
//! Empyreal Voyager {1}{G}{U}
//! Creature — Vedalken Scout, 2/3
//!
//! Flying, trample
//! Whenever this creature deals combat damage to a player, you get that many {E} (energy counters).
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmpyrealVoyager
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddPlayerCounters {
                player: you(),
                kind: CounterKind::Energy,
                count: Amount::Carried,
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
