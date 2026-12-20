// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom Whisperer {3}{B}{B}
//! Creature — Nightmare Demon, 6/6
//!
//! Flying, trample
//! Pay 2 life: Surveil 2. (Look at the top two cards of your library, then put any number of them
//! into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Phase draft b9191890faf3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomWhisperer
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(2)])).effect(&surveil(you(), 2))
    ])
    .card();
