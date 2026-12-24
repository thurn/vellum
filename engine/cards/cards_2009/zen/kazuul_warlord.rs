// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazuul Warlord {4}{R}
//! Creature — Minotaur Warrior Ally, 3/3
//!
//! Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on each
//! Ally creature you control.
// End of the generated card header.
// Provisional (unread 6b96c1be9dec, rulings, ui): `just set debt` says what is left to settle.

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
