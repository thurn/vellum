// Generated from the card store by `just card header`: notes go below the end marker.
//! Maggot Carrier {B}
//! Creature — Zombie, 1/1
//!
//! When this creature enters, each player loses 1 life.
// End of the generated card header.
// Provisional (unread 81b2080b89cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaggotCarrier
    .abilities(&[when_enters(&lose_life(each_player(), 1))])
    .card();
