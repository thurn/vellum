// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriekgeist {1}{U}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player mills two cards.
// End of the generated card header.
// Phase draft c002a437991a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shriekgeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&mill(that_player(), 2)),
    ])
    .card();
