// Generated from the card store by `just card header`: notes go below the end marker.
//! Teroh's Faithful {3}{W}
//! Creature — Human Cleric, 1/4
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread 77818387d4ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerohsFaithful
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
