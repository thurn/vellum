// Generated from the card store by `just card header`: notes go below the end marker.
//! Tree of Redemption {3}{G}
//! Creature — Plant, 0/13
//!
//! Defender
//! {T}: Exchange your life total with this creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreeOfRedemption
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP).effect(&exchange_life_and_toughness(you(), this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
