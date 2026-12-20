// Generated from the card store by `just card header`: notes go below the end marker.
//! Enatu Golem {6}
//! Artifact Creature — Golem, 3/5
//!
//! When this creature dies, you gain 4 life.
// End of the generated card header.
// Phase draft faed7f5a8611: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnatuGolem
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 4))])
    .card();
