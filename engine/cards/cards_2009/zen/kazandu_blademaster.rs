// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazandu Blademaster {W}{W}
//! Creature — Human Soldier Ally, 1/1
//!
//! First strike, vigilance
//! Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Phase draft 53db65eee159: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KazanduBlademaster
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
