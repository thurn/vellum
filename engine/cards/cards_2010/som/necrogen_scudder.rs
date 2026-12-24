// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Scudder {2}{B}
//! Creature — Phyrexian Horror, 3/3
//!
//! Flying
//! When this creature enters, you lose 3 life.
// End of the generated card header.
// Provisional (unread ca3921d71978, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecrogenScudder
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 3))])
    .card();
