// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarulf, Realm Eater {1}{B}{G}
//! Legendary Creature — Wolf, 3/3
//!
//! Whenever a permanent an opponent controls is put into a graveyard from the battlefield, put a
//! +1/+1 counter on Sarulf.
//! At the beginning of your upkeep, if Sarulf has one or more +1/+1 counters on it, you may remove
//! all of them. If you do, exile each other nonland permanent with mana value less than or equal to
//! the number of counters removed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const COUNTERS: Amount = Amount::Counters(this(), CounterKind::PlusOne);

pub static CARD: CardDef = Printed::SarulfRealmEater
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::PutIntoGraveyard {
                from: Some(Zone::Battlefield),
            },
            Subject::A(Filter::Whose(&Players::EachOpponent)),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                COUNTERS,
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may(
                    you(),
                    &Effect::Counters(CounterEffect::RemoveCounters {
                        objects: this(),
                        kind: Some(CounterKind::PlusOne),
                        count: COUNTERS,
                        up_to: false,
                    }),
                ),
                if_then(
                    Condition::Did,
                    &exile(Objects::Other(&permanents(Filter::All(&[
                        nonland(),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::AtMost,
                            StatValue::Amount(&Amount::ThatMany),
                        ),
                    ])))),
                ),
            ])),
    ])
    .card();
