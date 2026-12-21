// Generated from the card store by `just card header`: notes go below the end marker.
//! Windrider Patrol {3}{U}{U}
//! Creature — Merfolk Wizard, 4/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, scry 2. (Look at the top two cards of
//! your library, then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Phase draft 6715d41c9682: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindriderPatrol
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&scry(you(), 2)),
    ])
    .card();
