// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of the Feast {1}{B}{B}
//! Enchantment Creature — Demon, 5/5
//!
//! Flying
//! At the beginning of your upkeep, each opponent draws a card.
// End of the generated card header.
// Provisional (unread 6c6d881dee85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfTheFeast
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&draw(each_opponent(), 1)),
    ])
    .card();
