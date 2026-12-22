// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Harbinger {2}{W}
//! Creature — Kithkin Wizard, 1/3
//!
//! When this creature enters, you may search your library for a Kithkin card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Phase draft be6b20ba76ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinHarbinger
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Kithkin),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
