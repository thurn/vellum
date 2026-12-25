// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Vampire {3}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Flying
//! At the beginning of your upkeep, you may sacrifice a nonartifact creature. If you do, put a
//! +1/+1 counter on this creature. If you don't, tap this creature.
// End of the generated card header.
// Provisional (unread 8345c60fbcd8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousVampire
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    ]),
                    1,
                ),
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    if_then(Condition::Not(&Condition::Did), &Effect::Tap(this())),
                ]),
            ),
        ])),
    ])
    .card();
