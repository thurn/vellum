// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Adephage {5}{G}{G}
//! Creature — Insect, 7/7
//!
//! Trample
//! Whenever this creature deals combat damage to a player, create a token that's a copy of this
//! creature.
// End of the generated card header.
// Phase draft 246f9006af42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantAdephage
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&create_copy(you(), this())),
    ])
    .card();
