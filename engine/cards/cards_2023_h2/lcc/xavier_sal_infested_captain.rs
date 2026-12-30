// Generated from the card store by `just card header`: notes go below the end marker.
//! Xavier Sal, Infested Captain {B}{G}{U}
//! Legendary Creature — Human Fungus Pirate, 3/3
//!
//! {T}, Remove a counter from another permanent you control: Populate. Activate only as a sorcery.
//! (Create a token that's a copy of a creature token you control.)
//! {T}, Sacrifice another creature: Proliferate. Activate only as a sorcery. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, CostAction, Measure};

pub static CARD: CardDef = Printed::XavierSalInfestedCaptain
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::RemoveCounter(None),
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                    other: true,
                    measure: Measure::Count(1),
                },
            ),
        ]))
        .as_a_sorcery()
        .effect(&populate()),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ]))
        .as_a_sorcery()
        .effect(&Effect::Proliferate),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
