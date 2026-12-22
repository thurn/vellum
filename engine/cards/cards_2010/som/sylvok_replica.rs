// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvok Replica {3}
//! Artifact Creature — Shaman, 1/3
//!
//! {G}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft 4bceef449cc1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvokReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
