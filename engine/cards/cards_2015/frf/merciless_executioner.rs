// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Executioner {2}{B}
//! Creature — Orc Warrior, 3/1
//!
//! When this creature enters, each player sacrifices a creature of their choice.
// End of the generated card header.
// Phase draft 7a2c19285396: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessExecutioner
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
