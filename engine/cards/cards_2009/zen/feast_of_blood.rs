// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of Blood {1}{B}
//! Sorcery
//!
//! Cast this spell only if you control two or more Vampires.
//! Destroy target creature. You gain 4 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeastOfBlood
    .cast_only_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Vampire),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(2),
    ))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), gain_life(you(), 4)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
