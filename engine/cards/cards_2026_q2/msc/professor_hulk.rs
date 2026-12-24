// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor Hulk {4}{U}{U}
//! Legendary Creature — Gamma Scientist Hero, 6/6
//!
//! Trample
//! Whenever Professor Hulk deals combat damage to a player, draw that many cards.
// End of the generated card header.
// Provisional (unread 9be488be5f01, rulings, ui): `just set debt` says what is left to settle.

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
