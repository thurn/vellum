// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Harbinger {3}{U}
//! Creature — Merfolk Wizard, 2/3
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! When this creature enters, you may search your library for a Merfolk card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread b060ff75a1bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowHarbinger
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Merfolk),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
