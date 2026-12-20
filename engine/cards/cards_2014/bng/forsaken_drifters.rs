// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken Drifters {3}{B}
//! Creature — Zombie, 4/2
//!
//! When this creature dies, mill four cards.
// End of the generated card header.
// Phase draft 96f81fd8354e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenDrifters
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&mill(you(), 4))])
    .card();
