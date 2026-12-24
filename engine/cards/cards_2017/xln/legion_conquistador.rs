// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Conquistador {2}{W}
//! Creature — Vampire Soldier, 2/2
//!
//! When this creature enters, you may search your library for any number of cards named Legion
//! Conquistador, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 46d0c9b27b6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegionConquistador
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Legion Conquistador"),
            count: Amount::Fixed(u8::MAX),
            found: Found::RevealToHand,
        },
    ))])
    .card();
