// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo, Retired Burglar {1}{U}{R}
//! Legendary Creature — Halfling Rogue, 1/3
//!
//! When Bilbo enters or leaves the battlefield, the Ring tempts you.
//! Whenever Bilbo deals combat damage to a player, create a Treasure token.
// End of the generated card header.
// Phase draft d555f12a8854: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;
static JOINED_EFFECT_0: Effect = ring_tempts(you());

pub static CARD: CardDef = Printed::BilboRetiredBurglar
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
        &TREASURE,
    ]);
