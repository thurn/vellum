// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Reaper {3}{B}{B}{B}
//! Creature — Horror, 6/5
//!
//! Flying
//! When this creature enters, you lose 5 life.
// End of the generated card header.
// Provisional (unread ccfd297bf496, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadReaper
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 5))])
    .card();
