// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Disciple {2}{B}
//! Creature — Human Cleric, 3/1
//!
//! When this creature enters, each player sacrifices a creature or planeswalker of their choice.
// End of the generated card header.
// Provisional (unread 9b0f430c319e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsDisciple
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]),
        1,
    ))])
    .card();
