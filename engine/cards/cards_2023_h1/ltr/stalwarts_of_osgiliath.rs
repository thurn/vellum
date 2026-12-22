// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalwarts of Osgiliath {4}{W}
//! Creature — Human Soldier, 4/3
//!
//! When this creature enters, the Ring tempts you.
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft a811c8352b32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::StalwartsOfOsgiliath
        .abilities(&[
            when_enters(&ring_tempts(you())),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card()
        .creating(&[
            crate::designations::RING_LEVELS[0],
            crate::designations::RING_LEVELS[1],
            crate::designations::RING_LEVELS[2],
            crate::designations::RING_LEVELS[3],
        ]);
