// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Prey {G}
//! Creature — Horse, 1/1
//!
//! Whenever this creature becomes blocked, you gain 1 life.
// End of the generated card header.
// Phase draft 679e98fba5a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredPrey
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&gain_life(you(), 1))])
    .card();
