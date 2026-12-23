// Generated from the card store by `just card header`: notes go below the end marker.
//! Denzilore Fatehold {1}{W}{U}{U}
//! Legendary Creature — Elder Sphinx, 3/4
//!
//! Flash
//! Flying
//! Whenever you scry or surveil, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft f154eb72514f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenziloreFatehold
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::scries_or_surveils(Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
