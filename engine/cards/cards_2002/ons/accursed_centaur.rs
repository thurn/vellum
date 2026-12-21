// Generated from the card store by `just card header`: notes go below the end marker.
//! Accursed Centaur {B}
//! Creature — Zombie Centaur, 2/2
//!
//! When this creature enters, sacrifice a creature.
// End of the generated card header.
// Phase draft dac14b4808e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AccursedCentaur
    .abilities(&[when_enters(&sacrifice_chosen(
        you(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
