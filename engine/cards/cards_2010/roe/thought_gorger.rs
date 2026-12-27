// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Gorger {2}{B}{B}
//! Creature — Horror, 2/2
//!
//! Trample
//! When this creature enters, put a +1/+1 counter on it for each card in your hand. If you do,
//! discard your hand.
//! When this creature leaves the battlefield, draw a card for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtGorger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            },
            if_then(
                Condition::Did,
                &Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
            ),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::PlusOne),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
