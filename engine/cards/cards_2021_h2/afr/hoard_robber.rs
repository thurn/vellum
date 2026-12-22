// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoard Robber {1}{B}
//! Creature — Tiefling Rogue, 1/3
//!
//! Whenever this creature deals combat damage to a player, create a Treasure token. (It's an
//! artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 1b8c212162b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HoardRobber
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
