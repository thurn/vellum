// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth King's Lieutenant {G}{W}
//! Creature — Human Soldier Ally, 1/1
//!
//! Trample
//! When this creature enters, put a +1/+1 counter on each other Ally creature you control.
//! Whenever another Ally you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft a96425b75a33: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EarthKingsLieutenant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Ally),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
