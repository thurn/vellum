// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Tauntings {2}{B}
//! Kindred Enchantment — Faerie
//!
//! Whenever you cast a spell during an opponent's turn, you may have each opponent lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieTauntings
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .effect(&may(you(), &lose_life(each_opponent(), 1))),
    ])
    .card();
