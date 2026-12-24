// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye Collector {B}
//! Creature — Faerie, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, each player mills a card. (Each player
//! puts the top card of their library into their graveyard.)
// End of the generated card header.
// Phase draft 597c366d6ad5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeCollector
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&mill(each_player(), 1)),
    ])
    .card();
