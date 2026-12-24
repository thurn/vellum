// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Skaab {2}{U}
//! Creature — Zombie Warrior, 1/4
//!
//! When this creature enters, mill four cards.
// End of the generated card header.
// Provisional (unread fc198db73a48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredSkaab
    .abilities(&[when_enters(&mill(you(), 4))])
    .card();
