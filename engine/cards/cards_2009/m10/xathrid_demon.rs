// Generated from the card store by `just card header`: notes go below the end marker.
//! Xathrid Demon {3}{B}{B}{B}
//! Creature — Demon, 7/7
//!
//! Flying, trample
//! At the beginning of your upkeep, sacrifice a creature other than this creature, then each
//! opponent loses life equal to the sacrificed creature's power. If you can't sacrifice a creature,
//! tap this creature and you lose 7 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XathridDemon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::SacrificeChosen {
                player: you(),
                filter: Filter::Types(Types::CREATURE),
                count: Amount::Fixed(1),
                distinct_types: Types::NONE,
                other: true,
            },
            if_else(
                Condition::Did,
                &Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::Power(Objects::Sacrificed),
                },
                &sequence(&[Effect::Tap(this()), lose_life(you(), 7)]),
            ),
        ])),
    ])
    .card();
