// Generated from the card store by `just card header`: notes go below the end marker.
//! Icy Manipulator {4}
//! Artifact
//!
//! {1}, {T}: Tap target artifact, creature, or land.
// End of the generated card header.
// Phase draft b6035026acfc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcyManipulator
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
