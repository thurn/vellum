// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Harbinger {2}{B}
//! Creature — Goblin Shaman, 2/1
//!
//! When this creature enters, you may search your library for a Goblin card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 25aef8bace4b, rulings, ui): `just set debt` says what is left to settle.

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
