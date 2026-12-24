// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Imp {B}{B}
//! Creature — Imp, 2/2
//!
//! Flying
//! When this creature enters, you lose 2 life.
// End of the generated card header.
// Provisional (unread 83374ec73d15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulImp
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 2))])
    .card();
