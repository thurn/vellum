// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritual Guardian {3}{W}{W}
//! Creature — Spirit, 3/4
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread 6a43a1939243, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritualGuardian
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
