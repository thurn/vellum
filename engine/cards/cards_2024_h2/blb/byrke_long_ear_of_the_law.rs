// Generated from the card store by `just card header`: notes go below the end marker.
//! Byrke, Long Ear of the Law {4}{G}{W}
//! Legendary Creature — Rabbit Soldier, 4/4
//!
//! Vigilance
//! When Byrke enters, put a +1/+1 counter on each of up to two target creatures.
//! Whenever a creature you control with a +1/+1 counter on it attacks, double the number of +1/+1
//! counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef =
    Printed::ByrkeLongEarOfTheLaw
        .keywords(Keywords::VIGILANCE)
        .abilities(&[
            when_enters(&add_counters(target(), CounterKind::PlusOne, 1))
                .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature())),
            Ability::triggered(&Trigger::of(
                TriggerEvent::Attacks,
                Subject::A(Filter::All(&[
                    creature(),
                    yours(),
                    with_counter(CounterKind::PlusOne),
                ])),
            ))
            .effect(&double_counters(Objects::TriggeredOn, CounterKind::PlusOne)),
        ])
        .card();
