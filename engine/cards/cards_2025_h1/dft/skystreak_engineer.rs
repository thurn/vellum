// Generated from the card store by `just card header`: notes go below the end marker.
//! Skystreak Engineer {1}{U}
//! Creature — Human Pilot, 1/3
//!
//! Flying
//! Exhaust — {4}{U}: Put two +1/+1 counters on this creature. (Activate each exhaust ability only
//! once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkystreakEngineer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{U}")))
        .exhaust()
        .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
