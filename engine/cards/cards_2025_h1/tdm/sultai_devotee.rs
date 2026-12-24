// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Devotee {1}{G}
//! Creature — Zombie Snake Druid, 2/1
//!
//! Deathtouch
//! {1}: Add {B}, {G}, or {U}. Activate only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiDevotee
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::mana(
        Cost::mana(mana("{1}")),
        ManaSet {
            colors: 0b01_0110,
            amount: 1,
        },
    )
    .once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
