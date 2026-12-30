// Generated from the card store by `just card header`: notes go below the end marker.
//! Shelkin Brownie {1}{G}
//! Creature — Ouphe, 1/1
//!
//! {T}: Target creature loses all "bands with other" abilities until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShelkinBrownie
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::LoseBandsWithOther],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
