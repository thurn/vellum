// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Peacemaker {1}{G}{W}
//! Creature — Centaur Cleric, 3/3
//!
//! When this creature enters, each player gains 4 life.
// End of the generated card header.
// Provisional (unread 067dbd80a6b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurPeacemaker
    .abilities(&[when_enters(&gain_life(each_player(), 4))])
    .card();
