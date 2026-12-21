// Generated from the card store by `just card header`: notes go below the end marker.
//! Westfold Rider {1}{W}
//! Creature — Human Knight, 3/1
//!
//! Sacrifice this creature: Destroy target artifact or enchantment. Activate only as a sorcery.
// End of the generated card header.
// Phase draft f2549300b969: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WestfoldRider
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
