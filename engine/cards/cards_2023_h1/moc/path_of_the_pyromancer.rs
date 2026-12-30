// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Pyromancer {4}{R}
//! Sorcery
//!
//! Discard all the cards in your hand. Add {R} for each card discarded this way, then draw that
//! many cards plus one.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathOfThePyromancer
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        add_mana_of_kind(you(), ManaColor::Red, Amount::ThatMany),
        Effect::Draw {
            player: you(),
            count: Amount::Plus(1, &Amount::ThatMany),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
