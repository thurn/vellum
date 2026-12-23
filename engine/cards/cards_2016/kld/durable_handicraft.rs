// Generated from the card store by `just card header`: notes go below the end marker.
//! Durable Handicraft {1}{G}
//! Enchantment
//!
//! Whenever a creature you control enters, you may pay {1}. If you do, put a +1/+1 counter on that
//! creature.
//! {5}{G}, Sacrifice this enchantment: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft f86f637f3282: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DurableHandicraft
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &add_counters(that_card(), CounterKind::PlusOne, 1),
            ),
        ])),
        Ability::activated(Cost::of(mana("{5}{G}"), &[CostPart::SACRIFICE])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
