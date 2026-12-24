// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Cavalier {3}{W}
//! Creature — Human Soldier, 2/2
//!
//! First strike
//! When this creature enters, you may search your library for a card named Daru Cavalier, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread f7a980c5ea1d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaruCavalier
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&may(
        you(),
        &search(you(), Filter::Named("Daru Cavalier"), Found::RevealToHand),
    ))])
    .card();
