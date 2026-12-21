// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Starfish {1}{B}
//! Creature — Starfish, 0/3
//!
//! {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft e7d7a4df2570: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterStarfish
    .abilities(&[Ability::activated(Cost::TAP).effect(&surveil(you(), 1))])
    .card();
