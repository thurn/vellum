// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Verdict {3}{W}
//! Instant
//!
//! Destroy target attacking or blocking creature.
// End of the generated card header.
// Phase draft 1b6ae42700ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineVerdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
