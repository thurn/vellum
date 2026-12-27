// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorel of the Hull Clade {1}{G}{U}
//! Legendary Creature — Human Merfolk, 1/4
//!
//! {G}{U}, {T}: Double the number of each kind of counter on target artifact, creature, or land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VorelOfTheHullClade
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ])))
            .effect(&double_each_kind_of_counter(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
