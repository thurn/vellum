// Generated from the card store by `just card header`: notes go below the end marker.
//! Political Triumph {W}
//! Enchantment — Plan
//!
//! Whenever a creature you control enters, scry 1 and put a plan counter on this enchantment.
//! When the fourth plan counter is put on this enchantment, sacrifice it, draw a card, and put a
//! +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PoliticalTriumph
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            scry(you(), 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            4,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            draw(you(), 1),
            add_counters(
                permanents(Filter::All(&[creature(), yours()])),
                CounterKind::PlusOne,
                1,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
