// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare Sower {3}{B}
//! Creature — Faerie Assassin, 2/3
//!
//! Flying, lifelink
//! Whenever you cast a spell during an opponent's turn, put a -1/-1 counter on up to one target
//! creature.
// End of the generated card header.
// Provisional (unread 5e502d8cfb3f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightmareSower
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
