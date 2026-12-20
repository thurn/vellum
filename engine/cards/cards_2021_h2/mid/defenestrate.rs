// Generated from the card store by `just card header`: notes go below the end marker.
//! Defenestrate {2}{B}
//! Instant
//!
//! Destroy target creature without flying.
// End of the generated card header.
// Phase draft c3546f00ea7b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Defenestrate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
