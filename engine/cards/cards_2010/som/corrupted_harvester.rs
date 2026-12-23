// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Harvester {4}{B}{B}
//! Creature — Phyrexian Horror, 6/3
//!
//! {B}, Sacrifice a creature: Regenerate this creature.
// End of the generated card header.
// Phase draft 26b8da32e855: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptedHarvester
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&regenerate(this()))])
    .card();
