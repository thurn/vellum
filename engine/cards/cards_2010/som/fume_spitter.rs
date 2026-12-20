// Generated from the card store by `just card header`: notes go below the end marker.
//! Fume Spitter {B}
//! Creature — Phyrexian Horror, 1/1
//!
//! Sacrifice this creature: Put a -1/-1 counter on target creature.
// End of the generated card header.
// Phase draft a45e90e45caa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FumeSpitter
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
