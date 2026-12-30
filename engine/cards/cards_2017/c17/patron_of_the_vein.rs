// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Vein {4}{B}{B}
//! Creature — Vampire Shaman, 4/4
//!
//! Flying
//! When this creature enters, destroy target creature an opponent controls.
//! Whenever a creature an opponent controls dies, exile it and put a +1/+1 counter on each Vampire
//! you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::PatronOfTheVein
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            add_counters(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
