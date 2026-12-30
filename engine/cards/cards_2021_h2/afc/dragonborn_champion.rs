// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonborn Champion {2}{R}{G}
//! Creature — Dragon Warrior, 5/3
//!
//! Trample
//! Whenever a source you control deals 5 or more damage to a player, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonbornChampion
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::deals_at_least_to_player(
                vellum_card::Subject::A(Filter::Whose(&Players::You)),
                5,
            )
        },
    )
    .effect(&draw(you(), 1))])
    .card();
