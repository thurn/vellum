// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka Captain {2}{W}
//! Creature — Human Soldier, 1/1
//!
//! First strike
//! Whenever this creature attacks, bolster 1. (Choose a creature with the least toughness among
//! creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 7a8c47cf973c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromokaCaptain
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[whenever_attacks(&bolster(1))])
    .card();
