// Generated from the card store by `just card header`: notes go below the end marker.
//! Laboratory Brute {3}{U}
//! Creature — Zombie Horror, 3/3
//!
//! When this creature enters, mill four cards.
// End of the generated card header.
// Provisional (unread d2b7f22652be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaboratoryBrute
    .abilities(&[when_enters(&mill(you(), 4))])
    .card();
