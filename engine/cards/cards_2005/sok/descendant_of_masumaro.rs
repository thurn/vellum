// Generated from the card store by `just card header`: notes go below the end marker.
//! Descendant of Masumaro {2}{G}
//! Creature — Human Monk, 1/1
//!
//! At the beginning of your upkeep, put a +1/+1 counter on this creature for each card in your
//! hand, then remove a +1/+1 counter from this creature for each card in target opponent's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DescendantOfMasumaro
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                Effect::Counters(CounterEffect::RemoveCounters {
                    objects: this(),
                    kind: Some(CounterKind::PlusOne),
                    count: Amount::Count(&hand_of(&Players::Target(SpecIx::new(0)))),
                    up_to: false,
                }),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
