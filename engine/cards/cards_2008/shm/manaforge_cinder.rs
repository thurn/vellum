// Generated from the card store by `just card header`: notes go below the end marker.
//! Manaforge Cinder {B/R}
//! Creature — Elemental Shaman, 1/1
//!
//! {1}: Add {B} or {R}. Activate no more than three times each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaforgeCinder
    .abilities(&[Ability::mana(
        Cost::mana(mana("{1}")),
        ManaSet {
            colors: ManaSet::one(ManaColor::Black).colors | ManaSet::one(ManaColor::Red).colors,
            amount: 1,
        },
    )
    .activate_three_times_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
