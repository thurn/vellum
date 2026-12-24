// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Recruiter {2}{R}
//! Creature — Human Advisor, 1/1
//!
//! When this creature enters, search your library for a creature card with power 2 or less, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 896459fb9af5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialRecruiter
    .abilities(&[when_enters(&search(
        you(),
        Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        Found::RevealToHand,
    ))])
    .card();
