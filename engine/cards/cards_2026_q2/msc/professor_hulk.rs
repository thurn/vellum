// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor Hulk {4}{U}{U}
//! Legendary Creature — Gamma Scientist Hero, 6/6
//!
//! Trample
//! Whenever Professor Hulk deals combat damage to a player, draw that many cards.
// End of the generated card header.
// Phase draft 9be488be5f01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfessorHulk
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();
