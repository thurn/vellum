// Generated from the card store by `just card header`: notes go below the end marker.
//! Savior of the Sleeping {2}{W}
//! Creature — Human Knight, 2/3
//!
//! Vigilance
//! Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Phase draft c4feca17694d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SaviorOfTheSleeping
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
