// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazard of the Dunes {3}{G}
//! Creature — Wurm, 4/4
//!
//! Reach, trample
//! Exhaust — {6}{G}: Put three +1/+1 counters on this creature. (Activate each exhaust ability only
//! once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazardOfTheDunes
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::activated(Cost::mana(mana("{6}{G}")))
        .exhaust()
        .effect(&add_counters(this(), CounterKind::PlusOne, 3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
