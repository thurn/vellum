// Generated from the card store by `just card header`: notes go below the end marker.
//! Wood Elves {2}{G}
//! Creature — Elf Scout, 1/1
//!
//! When this creature enters, search your library for a Forest card, put that card onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread e57d452b837f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodElves
    .abilities(&[when_enters(&search(
        you(),
        Filter::Subtype(Subtype::Forest),
        Found::ThatCardOntoBattlefield,
    ))])
    .card();
