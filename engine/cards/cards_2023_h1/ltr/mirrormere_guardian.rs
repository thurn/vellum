// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrormere Guardian {2}{G}
//! Creature — Dwarf Soldier, 4/2
//!
//! When this creature dies, the Ring tempts you.
// End of the generated card header.
// Provisional (unread 3a115443f5a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrormereGuardian
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&ring_tempts(you()))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
