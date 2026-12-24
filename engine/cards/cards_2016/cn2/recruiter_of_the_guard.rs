// Generated from the card store by `just card header`: notes go below the end marker.
//! Recruiter of the Guard {2}{W}
//! Creature — Human Soldier, 1/1
//!
//! When this creature enters, you may search your library for a creature card with toughness 2 or
//! less, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 4619746fdb79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecruiterOfTheGuard
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_most(2)]),
            Found::RevealToHand,
        ),
    ))])
    .card();
