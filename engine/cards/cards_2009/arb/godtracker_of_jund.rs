// Generated from the card store by `just card header`: notes go below the end marker.
//! Godtracker of Jund {1}{R}{G}
//! Creature — Elf Shaman, 2/2
//!
//! Whenever a creature you control with power 5 or greater enters, you may put a +1/+1 counter on
//! this creature.
// End of the generated card header.
// Phase draft bb814025a785: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(5),
    ])),
);

pub static CARD: CardDef = Printed::GodtrackerOfJund
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
