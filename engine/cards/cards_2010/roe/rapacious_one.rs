// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapacious One {5}{R}
//! Creature — Eldrazi Drone, 5/4
//!
//! Trample
//! Whenever this creature deals combat damage to a player, create that many 0/1 colorless Eldrazi
//! Spawn creature tokens. They have "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread a65b4821eb48, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::RapaciousOne
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &ELDRAZI_SPAWN, Amount::Carried, Arrival::NONE),
        ),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
