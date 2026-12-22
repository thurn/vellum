// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalia's Lancers {3}{W}{W}
//! Creature — Human Knight, 4/4
//!
//! First strike
//! When this creature enters, you may search your library for a legendary card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Phase draft 6aff6e6e7eb4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThaliasLancers
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Supertypes(Supertypes::LEGENDARY),
            Found::RevealToHand,
        ),
    ))])
    .card();
