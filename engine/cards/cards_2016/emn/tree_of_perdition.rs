// Generated from the card store by `just card header`: notes go below the end marker.
//! Tree of Perdition {3}{B}
//! Creature — Plant, 0/13
//!
//! Defender
//! {T}: Exchange target opponent's life total with this creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreeOfPerdition
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::opponent())
        .effect(&exchange_life_and_toughness(target_player(), this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
