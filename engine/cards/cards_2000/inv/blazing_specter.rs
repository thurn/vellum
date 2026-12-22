// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Specter {2}{B}{R}
//! Creature — Specter, 2/2
//!
//! Flying, haste
//! Whenever this creature deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Phase draft dd5fd4885eb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingSpecter
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
    ])
    .card();
