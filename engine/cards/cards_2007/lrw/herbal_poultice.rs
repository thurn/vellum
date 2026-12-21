// Generated from the card store by `just card header`: notes go below the end marker.
//! Herbal Poultice {0}
//! Artifact
//!
//! {3}, Sacrifice this artifact: Regenerate target creature.
// End of the generated card header.
// Phase draft 0ce7f9d367ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerbalPoultice
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
