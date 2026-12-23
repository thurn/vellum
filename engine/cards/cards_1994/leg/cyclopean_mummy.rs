// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclopean Mummy {1}{B}
//! Creature — Zombie, 2/1
//!
//! When this creature dies, exile it.
// End of the generated card header.
// Phase draft 74d546b1405b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopeanMummy
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&exile(Objects::TriggeredOnIn(Zone::Graveyard)))
    ])
    .card();
