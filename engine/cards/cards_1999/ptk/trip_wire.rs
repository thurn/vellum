// Generated from the card store by `just card header`: notes go below the end marker.
//! Trip Wire {2}{G}
//! Sorcery
//!
//! Destroy target creature with horsemanship.
// End of the generated card header.
// Phase draft 177109ae47d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TripWire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::HORSEMANSHIP),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
