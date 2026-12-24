// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Executioner {2}{B}
//! Creature — Orc Warrior, 3/1
//!
//! When this creature enters, each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 7a2c19285396, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessExecutioner
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
