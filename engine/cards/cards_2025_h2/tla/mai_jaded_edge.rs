// Generated from the card store by `just card header`: notes go below the end marker.
//! Mai, Jaded Edge {1}{R}
//! Legendary Creature — Human Noble, 1/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Exhaust — {3}: Put a double strike counter on Mai. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaiJadedEdge
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::mana(mana("{3}")))
            .effect(&add_counters(this(), CounterKind::DoubleStrike, 1))
            .exhaust(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
