// Generated from the card store by `just card header`: notes go below the end marker.
//! Onulet {3}
//! Artifact Creature — Construct, 2/2
//!
//! When this creature dies, you gain 2 life.
// End of the generated card header.
// Phase draft 326cf56a0172: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Onulet
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 2))])
    .card();
