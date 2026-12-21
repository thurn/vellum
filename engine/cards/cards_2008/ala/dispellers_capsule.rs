// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispeller's Capsule {W}
//! Artifact
//!
//! {2}{W}, {T}, Sacrifice this artifact: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft 153727a9a6bc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DispellersCapsule
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
