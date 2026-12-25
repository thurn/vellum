// Generated from the card store by `just card header`: notes go below the end marker.
//! Bristly Bill, Spine Sower {1}{G}
//! Legendary Creature — Plant Druid, 2/2
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature.
//! {3}{G}{G}: Double the number of +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BristlyBillSpineSower
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{3}{G}{G}"))).effect(&double_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
        )),
    ])
    .card();
