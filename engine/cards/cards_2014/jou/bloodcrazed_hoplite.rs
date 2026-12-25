// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodcrazed Hoplite {1}{B}
//! Creature — Human Soldier, 2/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
//! Whenever a +1/+1 counter is put on this creature, remove a +1/+1 counter from target creature an
//! opponent controls.
// End of the generated card header.
// Provisional (unread a31a756be887, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::BloodcrazedHoplite
        .abilities(
            &[
                Ability::triggered(&Trigger::casts(Players::You, targets_this()))
                    .heroic()
                    .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
                Ability::triggered(
                    &const {
                        Trigger::counters_put(
                            Some(CounterKind::PlusOne),
                            vellum_card::Subject::This,
                        )
                    },
                )
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ))
                .effect(&remove_counters(target(), CounterKind::PlusOne, 1)),
            ],
        )
        .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
        .card();
