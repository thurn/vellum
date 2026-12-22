// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Faith {3}{W}{W}
//! Creature — Angel, 4/3
//!
//! Flying
//! Whenever this creature attacks, you gain 2 life.
// End of the generated card header.
// Phase draft 90929ed5aea3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfFaith
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&gain_life(you(), 2))])
    .card();
