// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel's Mercy {2}{W}{W}
//! Instant
//!
//! You gain 7 life.
// End of the generated card header.
// Phase draft bce93cb65123: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelsMercy
    .abilities(&[Ability::spell().effect(&gain_life(you(), 7))])
    .card();
