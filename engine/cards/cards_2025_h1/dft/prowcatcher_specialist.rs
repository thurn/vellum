// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowcatcher Specialist {1}{R}
//! Creature — Goblin Warrior, 2/1
//!
//! Haste
//! Exhaust — {3}{R}: Put two +1/+1 counters on this creature. (Activate each exhaust ability only
//! once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProwcatcherSpecialist
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .exhaust()
        .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
