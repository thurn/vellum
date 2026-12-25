// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyretic Prankster {1}{R}
//! Creature — Devil, 2/1
//!
//! {3}{B/P}: Transform this creature. Activate only as a sorcery. ({B/P} can be paid with either
//! {B} or 2 life.)
//!
//! Glistening Goremonger
//! Creature — Phyrexian Devil, 3/2
//!
//! When this creature dies, each opponent sacrifices an artifact or creature of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PyreticPrankster,
    PrintedShape::PyreticPrankster,
    &[
        Printed::PyreticPrankster.abilities(&[Ability::activated(Cost::mana(mana("{3}{B/P}")))
            .as_a_sorcery()
            .effect(&transform(this()))]),
        Printed::GlisteningGoremonger.abilities(&[Ability::triggered(&Trigger::DIES).effect(
            &sacrifice_chosen(
                each_opponent(),
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                1,
            ),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
