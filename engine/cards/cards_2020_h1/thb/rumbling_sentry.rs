// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Sentry {3}{W}{W}
//! Creature — Giant, 3/6
//!
//! When this creature enters, scry 1.
// End of the generated card header.
// Phase draft d92087c2495c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RumblingSentry
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
