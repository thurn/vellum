// Generated from the card store by `just card header`: notes go below the end marker.
//! Super Shredder {1}{B}
//! Legendary Creature — Mutant Ninja Human, 1/1
//!
//! Menace
//! Whenever another permanent leaves the battlefield, put a +1/+1 counter on Super Shredder.
// End of the generated card header.
// Phase draft 039baa64aaf0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuperShredder
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Leaves,
                vellum_card::Subject::Another(Filter::Any),
            )
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
