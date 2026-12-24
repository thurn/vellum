// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidus, Blitzball Star {1}{W}{U}
//! Legendary Creature — Human Warrior, 2/1
//!
//! Whenever an artifact you control enters, put a +1/+1 counter on Tidus.
//! Whenever Tidus attacks, tap target creature an opponent controls.
// End of the generated card header.
// Provisional (unread fcafa073eb17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TidusBlitzballStar
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
