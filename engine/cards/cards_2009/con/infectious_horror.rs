// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Horror {3}{B}
//! Creature — Zombie Horror, 2/2
//!
//! Whenever this creature attacks, each opponent loses 2 life.
// End of the generated card header.
// Phase draft 9115624d9895: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectiousHorror
    .abilities(&[whenever_attacks(&lose_life(each_opponent(), 2))])
    .card();
