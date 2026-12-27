// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Tyrant {4}{U}{B}{R}
//! Creature — Vampire, 5/5
//!
//! Flying, trample
//! At the beginning of your upkeep, each player loses 1 life. Put a +1/+1 counter on this creature
//! for each 1 life lost this way.
//! Whenever a player loses the game, put five +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodTyrant
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(Players::EachPlayer, 1),
            Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::PlusOne,
                count: Amount::ThatMany,
            },
        ])),
        Ability::triggered(&Trigger::player_loses(Players::EachPlayer)).effect(
            &Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::PlusOne,
                count: Amount::Fixed(5),
            },
        ),
    ])
    .card();
