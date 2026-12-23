// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire Shade {1}{B}
//! Creature — Shade, 1/1
//!
//! {B}, Sacrifice a Swamp: Put a +1/+1 counter on this creature. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 311b7a571a86: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MireShade
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Swamp))],
    ))
    .as_a_sorcery()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
