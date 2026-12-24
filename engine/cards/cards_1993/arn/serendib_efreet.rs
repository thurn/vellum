// Generated from the card store by `just card header`: notes go below the end marker.
//! Serendib Efreet {2}{U}
//! Creature — Efreet, 3/4
//!
//! Flying
//! At the beginning of your upkeep, this creature deals 1 damage to you.
// End of the generated card header.
// Provisional (unread b447d399d0e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerendibEfreet
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();
