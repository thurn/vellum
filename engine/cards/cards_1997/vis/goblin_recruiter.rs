// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Recruiter {1}{R}
//! Creature — Goblin, 1/1
//!
//! When this creature enters, search your library for any number of Goblin cards, reveal them, then
//! shuffle and put those cards on top in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRecruiter
    .abilities(&[when_enters(&Effect::Search {
        player: you(),
        filter: Filter::Subtype(Subtype::Goblin),
        count: Amount::Fixed(u8::MAX),
        found: Found::RevealOnTopAfterShuffle,
    })])
    .card();
