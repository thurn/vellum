// Generated from the card store by `just card header`: notes go below the end marker.
//! Guiding Hydra {X}{W}
//! Creature — Hydra Horror, 1/0
//!
//! This creature enters with X +1/+1 counters on it.
//! At the beginning of combat on your turn, you may remove a +1/+1 counter from this creature. If
//! you do, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (unread b09e815f1da3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuidingHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(you(), &remove_counters(this(), CounterKind::PlusOne, 1)),
                if_then(
                    Condition::Did,
                    &add_counters(
                        Objects::Other(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        CounterKind::PlusOne,
                        1,
                    ),
                ),
            ]),
        ),
    ])
    .card();
