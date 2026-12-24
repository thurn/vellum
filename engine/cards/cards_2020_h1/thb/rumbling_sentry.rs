// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Sentry {3}{W}{W}
//! Creature — Giant, 3/6
//!
//! When this creature enters, scry 1.
// End of the generated card header.
// Provisional (unread d92087c2495c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RumblingSentry
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
