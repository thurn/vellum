// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Failed Tests {4}{U}
//! Enchantment Creature — Nightmare, 2/7
//!
//! Whenever this creature deals combat damage to a player, draw that many cards.
// End of the generated card header.
// Phase draft ab6dd0ad9c7e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfFailedTests
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();
