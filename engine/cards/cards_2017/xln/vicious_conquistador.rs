// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Conquistador {B}
//! Creature — Vampire Soldier, 1/2
//!
//! Whenever this creature attacks, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 7e730f4a8044, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViciousConquistador
    .abilities(&[whenever_attacks(&lose_life(each_opponent(), 1))])
    .card();
