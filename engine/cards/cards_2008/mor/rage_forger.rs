// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage Forger {2}{R}
//! Creature — Elemental Shaman, 2/2
//!
//! When this creature enters, put a +1/+1 counter on each other Shaman creature you control.
//! Whenever a creature you control with a +1/+1 counter on it attacks, you may have that creature
//! deal 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread c3a3335c141f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::RageForger
    .abilities(&[
        when_enters(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Shaman),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&may(
                you(),
                &damage_from(
                    that_card(),
                    &Recipients::target(SpecIx::new(0)),
                    Amount::Fixed(1),
                ),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
