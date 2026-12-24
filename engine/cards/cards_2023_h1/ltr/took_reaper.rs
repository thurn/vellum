// Generated from the card store by `just card header`: notes go below the end marker.
//! Took Reaper {1}{W}
//! Creature — Halfling Peasant, 2/1
//!
//! When this creature dies, the Ring tempts you.
// End of the generated card header.
// Provisional (unread 7a96b82fbbb3, rulings, ui): `just set debt` says what is left to settle.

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
