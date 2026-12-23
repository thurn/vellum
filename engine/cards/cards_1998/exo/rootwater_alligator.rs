// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Alligator {3}{G}
//! Creature — Crocodile, 3/2
//!
//! Sacrifice a Forest: Regenerate this creature.
// End of the generated card header.
// Phase draft 1b248e23fa60: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterAlligator
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Forest,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
