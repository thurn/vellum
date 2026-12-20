// Generated from the card store by `just card header`: notes go below the end marker.
//! Spring of Eternal Peace {3}{G}{G}
//! Sorcery
//!
//! You gain 8 life.
// End of the generated card header.
// Phase draft 38ff9c14729c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringOfEternalPeace
    .abilities(&[Ability::spell().effect(&gain_life(you(), 8))])
    .card();
