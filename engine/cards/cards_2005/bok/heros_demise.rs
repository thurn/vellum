// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero's Demise {1}{B}
//! Instant
//!
//! Destroy target legendary creature.
// End of the generated card header.
// Phase draft 4a584005e101: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerosDemise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
