// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshbag Marauder {2}{B}
//! Creature — Zombie Warrior, 3/1
//!
//! When this creature enters, each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread c36fa48ee11b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshbagMarauder
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
