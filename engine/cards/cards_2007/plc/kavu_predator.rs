// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Predator {1}{G}
//! Creature — Kavu, 2/2
//!
//! Trample
//! Whenever an opponent gains life, put that many +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread 7611cb548a17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuPredator
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::gains_life(Players::EachOpponent)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
    ])
    .card();
