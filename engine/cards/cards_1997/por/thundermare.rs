// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundermare {5}{R}
//! Creature — Elemental Horse, 5/5
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! When this creature enters, tap all other creatures.
// End of the generated card header.
// Provisional (unread fa11b8092111, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thundermare
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&Effect::Tap(Objects::Other(&permanents(
        Filter::Types(Types::CREATURE),
    ))))])
    .card();
