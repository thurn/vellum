// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Harbinger {4}{R}
//! Creature — Giant Shaman, 3/4
//!
//! When this creature enters, you may search your library for a Giant card, reveal it, then shuffle
//! and put that card on top.
// End of the generated card header.
// Phase draft 109c4d4b76e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
