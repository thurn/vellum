// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromancer's Assistant {2}{B}
//! Creature — Zombie, 3/1
//!
//! When this creature enters, mill three cards.
// End of the generated card header.
// Phase draft 8ae048b93167: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecromancersAssistant
    .abilities(&[when_enters(&mill(you(), 3))])
    .card();
