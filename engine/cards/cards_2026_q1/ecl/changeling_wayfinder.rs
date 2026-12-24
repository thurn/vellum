// Generated from the card store by `just card header`: notes go below the end marker.
//! Changeling Wayfinder {3}
//! Creature — Shapeshifter, 1/2
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread ab5680d7c4fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChangelingWayfinder
    .keywords(Keywords::CHANGELING)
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
