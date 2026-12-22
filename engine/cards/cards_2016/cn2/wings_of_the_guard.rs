// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of the Guard {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
// End of the generated card header.
// Phase draft b5ce28e907ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfTheGuard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::MELEE])
    .card();
