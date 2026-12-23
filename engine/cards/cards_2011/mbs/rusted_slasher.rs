// Generated from the card store by `just card header`: notes go below the end marker.
//! Rusted Slasher {4}
//! Artifact Creature — Phyrexian Horror, 4/1
//!
//! Sacrifice an artifact: Regenerate this creature.
// End of the generated card header.
// Phase draft 56d378db8352: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustedSlasher
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
