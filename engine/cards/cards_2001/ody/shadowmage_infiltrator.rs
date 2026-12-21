// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowmage Infiltrator {1}{U}{B}
//! Creature — Human Wizard, 1/3
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Whenever this creature deals combat damage to a player, you may draw a card.
// End of the generated card header.
// Phase draft c007a5b5cfad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowmageInfiltrator
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
