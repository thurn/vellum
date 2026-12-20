// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom Blade {1}{B}
//! Instant
//!
//! Destroy target nonblack creature.
// End of the generated card header.
// Phase draft 1e8e20603f30: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomBlade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
