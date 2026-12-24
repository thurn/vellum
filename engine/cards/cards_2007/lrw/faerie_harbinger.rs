// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Harbinger {3}{U}
//! Creature — Faerie Wizard, 2/2
//!
//! Flash
//! Flying
//! When this creature enters, you may search your library for a Faerie card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 4a4862c85790, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieHarbinger
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Faerie),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
