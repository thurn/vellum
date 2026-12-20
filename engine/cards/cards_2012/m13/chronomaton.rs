// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronomaton {1}
//! Artifact Creature — Golem, 1/1
//!
//! {1}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 335b53cb7a7d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chronomaton
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
