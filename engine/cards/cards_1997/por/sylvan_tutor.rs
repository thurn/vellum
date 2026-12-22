// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Tutor {G}
//! Sorcery
//!
//! Search your library for a creature card, reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Phase draft 8253a577633f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::CREATURE),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
