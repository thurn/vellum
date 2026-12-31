// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel {4}
//! Artifact Creature — Shapeshifter, 1/1
//!
//! {0}: This creature's base toughness becomes equal to 1 plus the power of target creature
//! blocking or blocked by this creature. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sentinel
    .abilities(&[Ability::activated(Cost::mana(mana("{0}")))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::InCombatWith(CombatSide::Either, &this()),
        ])))
        .effect(&modify(
            this(),
            &[Modification::SetBaseToughness(&Amount::Plus(
                1,
                &Amount::Power(target()),
            ))],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
