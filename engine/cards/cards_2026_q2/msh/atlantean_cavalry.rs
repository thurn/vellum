// Generated from the card store by `just card header`: notes go below the end marker.
//! Atlantean Cavalry {2}{U}
//! Creature — Merfolk Soldier, 3/2
//!
//! Vigilance
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 18d528fc18c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::AtlanteanCavalry
        .keywords(Keywords::VIGILANCE)
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
