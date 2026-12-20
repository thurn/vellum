// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Key {2}
//! Artifact
//!
//! Flash
//! {3}, {T}: Untap target artifact.
// End of the generated card header.
// Phase draft 5a6f6c39d870: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicKey
    .keywords(Keywords::FLASH)
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Untap(target()))],
    )
    .card();
