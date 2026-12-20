// Generated from the card store by `just card header`: notes go below the end marker.
//! Rend Flesh {2}{B}
//! Instant — Arcane
//!
//! Destroy target non-Spirit creature.
// End of the generated card header.
// Phase draft 7e27d67fcc32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RendFlesh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spirit)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
