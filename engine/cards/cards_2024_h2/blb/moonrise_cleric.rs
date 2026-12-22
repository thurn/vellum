// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonrise Cleric {1}{W/B}{W/B}
//! Creature — Bat Cleric, 2/3
//!
//! Flying
//! Whenever this creature attacks, you gain 1 life.
// End of the generated card header.
// Phase draft 9db672842776: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonriseCleric
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&gain_life(you(), 1))])
    .card();
