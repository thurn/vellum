// Generated from the card store by `just card header`: notes go below the end marker.
//! Rohirrim Lancer {R}
//! Creature — Human Knight, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature dies, the Ring tempts you.
// End of the generated card header.
// Provisional (unread 25e7e9ad24b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RohirrimLancer
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&ring_tempts(you()))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
