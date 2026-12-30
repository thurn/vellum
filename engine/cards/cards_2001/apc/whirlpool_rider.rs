// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlpool Rider {1}{U}
//! Creature — Merfolk, 1/1
//!
//! When this creature enters, shuffle the cards from your hand into your library, then draw that
//! many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlpoolRider
    .abilities(&[when_enters(&sequence(&[
        shuffle_into(you(), hand_of(&Players::You)),
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::The(ReferenceNoun::Card))])])
    .card();
