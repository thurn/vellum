// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Cudgels {1}
//! Artifact — Equipment
//!
//! {2}: Until end of turn, equipped creature gets +X/+0, where X is the number of times this
//! ability has resolved this turn.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzeCudgels
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::plus_pt_by(
                &Amount::TimesResolvedThisTurn,
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{1}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
