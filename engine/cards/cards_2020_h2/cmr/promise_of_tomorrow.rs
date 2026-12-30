// Generated from the card store by `just card header`: notes go below the end marker.
//! Promise of Tomorrow {2}{W}
//! Enchantment
//!
//! Whenever a creature you control dies, exile it.
//! At the beginning of each end step, if you control no creatures, sacrifice this enchantment and
//! return all cards exiled with it to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PromiseOfTomorrow
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .effect(&exile_linked(Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[
                sacrifice(this()),
                put_onto_battlefield(&PutOnto {
                    objects: exiled_with_this(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
    ])
    .card();
