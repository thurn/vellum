// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Harbinger {4}{R}
//! Creature — Giant Shaman, 3/4
//!
//! When this creature enters, you may search your library for a Giant card, reveal it, then shuffle
//! and put that card on top.
// End of the generated card header.
// Provisional (unread 109c4d4b76e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantHarbinger
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Giant),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
