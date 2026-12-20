// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazuul Warlord {4}{R}
//! Creature — Minotaur Warrior Ally, 3/3
//!
//! Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on each
//! Ally creature you control.
// End of the generated card header.
// Phase draft 6b96c1be9dec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KazuulWarlord
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Ally),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
    ))])
    .card();
