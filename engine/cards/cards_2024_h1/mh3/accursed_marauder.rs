// Generated from the card store by `just card header`: notes go below the end marker.
//! Accursed Marauder {1}{B}
//! Creature — Zombie Warrior, 2/1
//!
//! When this creature enters, each player sacrifices a nontoken creature of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AccursedMarauder
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
        1,
    ))])
    .card();
