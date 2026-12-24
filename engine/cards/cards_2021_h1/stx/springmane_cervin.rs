// Generated from the card store by `just card header`: notes go below the end marker.
//! Springmane Cervin {2}{G}
//! Creature — Elk, 3/2
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread e982a966ba6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringmaneCervin
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
