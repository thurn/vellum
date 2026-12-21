// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Brawler {2}{U}{B}
//! Creature — Human Pirate, 2/4
//!
//! Deathtouch
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Whenever this creature deals combat damage to a player, if you have the city's blessing, draw a
//! card.
// End of the generated card header.
// Phase draft 26a05b9de1c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeBrawler
    .keywords(Keywords::ASCEND.union(Keywords::DEATHTOUCH))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::CitysBlessing,
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
