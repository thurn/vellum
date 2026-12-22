// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Harbinger {3}{U}
//! Creature — Merfolk Wizard, 2/3
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! When this creature enters, you may search your library for a Merfolk card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Phase draft b060ff75a1bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
