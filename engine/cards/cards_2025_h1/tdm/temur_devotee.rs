// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Devotee {1}{U}
//! Creature — Human Druid, 3/3
//!
//! Defender
//! {1}: Add {G}, {U}, or {R}. Activate only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemurDevotee
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::mana(
        Cost::mana(mana("{1}")),
        ManaSet {
            colors: 0b01_1010,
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
