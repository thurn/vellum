// Generated from the card store by `just card header`: notes go below the end marker.
//! Changeling Wayfinder {3}
//! Creature — Shapeshifter, 1/2
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Phase draft ab5680d7c4fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
