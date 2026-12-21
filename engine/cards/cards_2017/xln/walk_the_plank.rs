// Generated from the card store by `just card header`: notes go below the end marker.
//! Walk the Plank {B}{B}
//! Sorcery
//!
//! Destroy target non-Merfolk creature.
// End of the generated card header.
// Phase draft 7ee249401d4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkThePlank
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Merfolk)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
