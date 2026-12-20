// Generated from the card store by `just card header`: notes go below the end marker.
//! Palace Familiar {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 872651ef0091: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalaceFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
