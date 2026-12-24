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
// Provisional (unread 26a05b9de1c1, rulings, ui): `just set debt` says what is left to settle.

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
