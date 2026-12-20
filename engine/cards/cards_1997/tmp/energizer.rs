// Generated from the card store by `just card header`: notes go below the end marker.
//! Energizer {4}
//! Artifact Creature — Juggernaut, 2/2
//!
//! {2}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 8671a5a7b331: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Energizer
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
