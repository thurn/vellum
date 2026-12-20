// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Scrapling {1}
//! Artifact Creature — Myr, 1/1
//!
//! Sacrifice this creature: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft 0becd3e9cb4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrScrapling
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
