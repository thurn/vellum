// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindmoil {4}{R}
//! Enchantment
//!
//! Whenever you cast a spell, put the cards in your hand on the bottom of your library in any
//! order, then draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindmoil
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&sequence(&[
            put_into_library(
                cards_in(Zone::Hand, &you(), Filter::Any),
                LibraryPosition::BottomAnyOrder,
            ),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
