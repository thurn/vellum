// Generated from the card store by `just card header`: notes go below the end marker.
//! Pacification Array {1}
//! Artifact
//!
//! {2}, {T}: Tap target artifact or creature.
// End of the generated card header.
// Phase draft 9f169734e2aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PacificationArray
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
