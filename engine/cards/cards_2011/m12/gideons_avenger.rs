// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Avenger {1}{W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever a creature an opponent controls becomes tapped, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 4a9ef4fa8872: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::GideonsAvenger
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
