// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Greatmaw {2}{G}
//! Creature — Hippo, 4/5
//!
//! When this creature enters, put two -1/-1 counters on target creature you control.
//! Whenever you put one or more -1/-1 counters on this creature, remove a -1/-1 counter from
//! another target creature you control.
// End of the generated card header.
// Provisional (unread c26c4a03b548, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantGreatmaw
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 2)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::MinusOne), vellum_card::Subject::This)
                    .batched()
                    .whose(Players::You)
            },
        )
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&remove_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
