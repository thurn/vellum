// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravkill {3}{B}
//! Instant
//!
//! Exile target creature or Spacecraft.
// End of the generated card header.
// Phase draft 27eedcdc31bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravkill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Spacecraft),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
