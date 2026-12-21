// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent Warrior {2}{B}
//! Creature — Snake Warrior, 3/3
//!
//! When this creature enters, you lose 3 life.
// End of the generated card header.
// Phase draft e3ee9e2deb05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentWarrior
    .abilities(&[when_enters(&lose_life(you(), 3))])
    .card();
