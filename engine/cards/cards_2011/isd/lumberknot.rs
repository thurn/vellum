// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumberknot {2}{G}{G}
//! Creature — Treefolk, 1/1
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Whenever a creature dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft f50430005596: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lumberknot
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
