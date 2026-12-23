// Generated from the card store by `just card header`: notes go below the end marker.
//! Odric's Outrider {3}{W}
//! Creature — Human Knight, 2/4
//!
//! Whenever this creature or another creature you control dies, put a +1/+1 counter on target
//! creature you control.
// End of the generated card header.
// Phase draft 9c22f720f48d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OdricsOutrider
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
