// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Gremlin {R}
//! Creature — Gremlin, 1/1
//!
//! {2}{R}, Sacrifice this creature: Destroy target artifact.
// End of the generated card header.
// Phase draft 371007d9bc88: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousGremlin
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
