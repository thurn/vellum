// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune-Sealed Wall {2}{U}
//! Artifact Creature — Wall, 0/6
//!
//! Defender
//! {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft 19dd5ebe6522: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneSealedWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP).effect(&surveil(you(), 1))])
    .card();
