// Generated from the card store by `just card header`: notes go below the end marker.
//! Metallurgeon {1}{W}
//! Artifact Creature — Human Artificer, 1/2
//!
//! {W}, {T}: Regenerate target artifact.
// End of the generated card header.
// Phase draft 88a44682bbc0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Metallurgeon
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&regenerate(target()))],
    )
    .card();
