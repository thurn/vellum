// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Interference {1}{U}
//! Instant
//!
//! Counter target artifact or creature spell unless its controller pays {4}.
// End of the generated card header.
// Phase draft 93b87f58edde: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralInterference
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&unless_its_controller_pays(&counter(target()), mana("{4}")))])
    .card();
