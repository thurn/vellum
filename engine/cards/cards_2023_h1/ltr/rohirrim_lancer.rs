// Generated from the card store by `just card header`: notes go below the end marker.
//! Rohirrim Lancer {R}
//! Creature — Human Knight, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature dies, the Ring tempts you.
// End of the generated card header.
// Phase draft 25e7e9ad24b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
