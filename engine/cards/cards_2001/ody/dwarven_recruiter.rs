// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Recruiter {2}{R}
//! Creature — Dwarf, 2/2
//!
//! When this creature enters, search your library for any number of Dwarf cards, reveal them, then
//! shuffle and put those cards on top in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenRecruiter
    .abilities(&[when_enters(&Effect::Search {
        player: Players::You,
        filter: Filter::Subtype(Subtype::Dwarf),
        count: Amount::Fixed(u8::MAX),
        found: Found::RevealOnTopAfterShuffle,
    })])
    .card();
