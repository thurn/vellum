// Generated from the card store by `just card header`: notes go below the end marker.
//! Sibsig Host {4}{B}
//! Creature — Zombie, 2/6
//!
//! When this creature enters, each player mills three cards.
// End of the generated card header.
// Provisional (unread 377b6b7f0998, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SibsigHost
    .abilities(&[when_enters(&mill(each_player(), 3))])
    .card();
