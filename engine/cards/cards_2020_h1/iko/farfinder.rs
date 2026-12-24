// Generated from the card store by `just card header`: notes go below the end marker.
//! Farfinder {3}
//! Creature — Fox, 1/1
//!
//! Vigilance
//! When this creature enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 80aaa93fcf48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Farfinder
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
