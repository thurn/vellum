// Generated from the card store by `just card header`: notes go below the end marker.
//! Took Reaper {1}{W}
//! Creature — Halfling Peasant, 2/1
//!
//! When this creature dies, the Ring tempts you.
// End of the generated card header.
// Phase draft 7a96b82fbbb3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TookReaper
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&ring_tempts(you()))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
