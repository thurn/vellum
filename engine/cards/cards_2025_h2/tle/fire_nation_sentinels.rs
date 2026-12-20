// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Sentinels {3}{B}{B}
//! Creature — Human Soldier, 4/4
//!
//! Whenever a nontoken creature an opponent controls dies, put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Phase draft 7bda3087703a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::FireNationSentinels
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
