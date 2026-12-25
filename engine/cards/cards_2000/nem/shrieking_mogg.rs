// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrieking Mogg {1}{R}
//! Creature — Goblin, 1/1
//!
//! Haste
//! When this creature enters, tap all other creatures.
// End of the generated card header.
// Provisional (unread 14b7d0fb8231, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekingMogg
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&Effect::Tap(Objects::Other(&permanents(
        Filter::Types(Types::CREATURE),
    ))))])
    .card();
