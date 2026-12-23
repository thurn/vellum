// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunneler Wurm {6}{G}{G}
//! Creature — Wurm, 6/6
//!
//! Discard a card: Regenerate this creature.
// End of the generated card header.
// Phase draft d7688e15a4f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TunnelerWurm
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
    ])
    .card();
