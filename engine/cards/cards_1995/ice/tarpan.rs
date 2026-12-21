// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarpan {G}
//! Creature — Horse, 1/1
//!
//! When this creature dies, you gain 1 life.
// End of the generated card header.
// Phase draft 94c601d8e712: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tarpan
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();
