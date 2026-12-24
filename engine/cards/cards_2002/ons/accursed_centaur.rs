// Generated from the card store by `just card header`: notes go below the end marker.
//! Accursed Centaur {B}
//! Creature — Zombie Centaur, 2/2
//!
//! When this creature enters, sacrifice a creature.
// End of the generated card header.
// Provisional (unread dac14b4808e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AccursedCentaur
    .abilities(&[when_enters(&sacrifice_chosen(
        you(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
