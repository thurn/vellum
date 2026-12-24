// Generated from the card store by `just card header`: notes go below the end marker.
//! Marching Duodrone {2}
//! Artifact Creature — Construct, 2/2
//!
//! Whenever this creature attacks, each player creates a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 2095e62ee1da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MarchingDuodrone
    .abilities(&[whenever_attacks(&create_tokens(
        each_player(),
        &TREASURE,
        1,
    ))])
    .card()
    .creating(&[&TREASURE]);
