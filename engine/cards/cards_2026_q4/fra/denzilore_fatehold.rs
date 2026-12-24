// Generated from the card store by `just card header`: notes go below the end marker.
//! Denzilore Fatehold {1}{W}{U}{U}
//! Legendary Creature — Elder Sphinx, 3/4
//!
//! Flash
//! Flying
//! Whenever you scry or surveil, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread f154eb72514f, rulings, ui): `just set debt` says what is left to settle.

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
