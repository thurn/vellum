// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Seahawk {4}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, you may search your library for a card named Screaming Seahawk,
//! reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 07400fdb7c0b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamingSeahawk
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Named("Screaming Seahawk"),
            Found::RevealToHand,
        ),
    ))])
    .card();
