// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Horror {3}{B}
//! Creature — Zombie Horror, 2/2
//!
//! Whenever this creature attacks, each opponent loses 2 life.
// End of the generated card header.
// Provisional (unread 9115624d9895, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectiousHorror
    .abilities(&[whenever_attacks(&lose_life(each_opponent(), 2))])
    .card();
