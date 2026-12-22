// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Vandal {1}{U}
//! Creature — Faerie Rogue, 1/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 0421c7de777e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::FaerieVandal
        .keywords(Keywords::FLASH.union(Keywords::FLYING))
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
