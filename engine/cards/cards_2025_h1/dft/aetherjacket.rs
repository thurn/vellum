// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherjacket {3}
//! Artifact Creature — Thopter, 2/1
//!
//! Flying, vigilance
//! {2}, {T}, Sacrifice this creature: Destroy another target artifact. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 99978dc5889c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aetherjacket
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)).other())
            .effect(&destroy(target())),
    ])
    .card();
