// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Rohirrim {3}{R}
//! Creature — Human Knight, 4/3
//!
//! When this creature enters, the Ring tempts you.
// End of the generated card header.
// Provisional (unread ac0e07aaedea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessRohirrim
    .abilities(&[when_enters(&ring_tempts(you()))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
