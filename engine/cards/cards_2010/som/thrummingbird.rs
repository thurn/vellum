// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrummingbird {1}{U}
//! Creature — Phyrexian Bird Horror, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 5874acb5e6ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thrummingbird
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Proliferate),
    ])
    .card();
