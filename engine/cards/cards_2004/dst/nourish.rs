// Generated from the card store by `just card header`: notes go below the end marker.
//! Nourish {G}{G}
//! Instant
//!
//! You gain 6 life.
// End of the generated card header.
// Phase draft bb9b41bd2bf7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nourish
    .abilities(&[Ability::spell().effect(&gain_life(you(), 6))])
    .card();
