// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalia's Lancers {3}{W}{W}
//! Creature — Human Knight, 4/4
//!
//! First strike
//! When this creature enters, you may search your library for a legendary card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 6aff6e6e7eb4, rulings, ui): `just set debt` says what is left to settle.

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
