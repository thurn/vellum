// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeblight's Ending {2}{B}
//! Kindred Instant — Elf
//!
//! Destroy target non-Elf creature.
// End of the generated card header.
// Phase draft e2d7dc48abec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeblightsEnding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Elf)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
