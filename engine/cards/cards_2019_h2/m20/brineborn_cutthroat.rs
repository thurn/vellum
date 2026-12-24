// Generated from the card store by `just card header`: notes go below the end marker.
//! Brineborn Cutthroat {1}{U}
//! Creature — Merfolk Pirate, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Whenever you cast a spell during an opponent's turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrinebornCutthroat
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
