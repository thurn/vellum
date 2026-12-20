// Generated from the card store by `just card header`: notes go below the end marker.
//! Oreplate Pangolin {1}{R}
//! Artifact Creature — Robot Pangolin, 2/2
//!
//! Whenever another artifact you control enters, you may pay {1}. If you do, put a +1/+1 counter on
//! this creature.
// End of the generated card header.
// Phase draft ae35aee850c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OreplatePangolin
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 1)),
    ]))])
    .card();
