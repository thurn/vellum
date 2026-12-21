// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritual Guardian {3}{W}{W}
//! Creature — Spirit, 3/4
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 6a43a1939243: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritualGuardian
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
