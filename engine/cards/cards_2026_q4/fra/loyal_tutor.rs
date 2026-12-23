// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Tutor {W}
//! Instant
//!
//! Search your library for a planeswalker card, reveal it, then shuffle and put that card on top.
// End of the generated card header.
// Phase draft 48a37f38b713: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalTutor
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::PLANESWALKER),
        Found::RevealOnTopAfterShuffle,
    ))])
    .card();
