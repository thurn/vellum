// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Harbinger {2}{B}
//! Creature — Goblin Shaman, 2/1
//!
//! When this creature enters, you may search your library for a Goblin card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Phase draft 25aef8bace4b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoggartHarbinger
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Goblin),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
