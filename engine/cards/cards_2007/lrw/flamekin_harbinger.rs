// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamekin Harbinger {R}
//! Creature — Elemental Shaman, 1/1
//!
//! When this creature enters, you may search your library for an Elemental card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 5c4ff3bdf4cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamekinHarbinger
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Elemental),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
