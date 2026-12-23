// Generated from the card store by `just card header`: notes go below the end marker.
//! Illvoi Operative {1}{U}
//! Creature — Jellyfish Rogue, 2/1
//!
//! Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllvoiOperative
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
