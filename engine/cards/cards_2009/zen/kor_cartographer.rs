// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Cartographer {3}{W}
//! Creature — Kor Scout, 2/2
//!
//! When this creature enters, you may search your library for a Plains card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread c6b2bb7f48c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorCartographer
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Plains),
            Found::OntoBattlefieldTapped,
        ),
    ))])
    .card();
