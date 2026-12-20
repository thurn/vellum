// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Demolition {2}{B}{B}
//! Sorcery
//!
//! Destroy target creature or Vehicle.
// End of the generated card header.
// Phase draft febb7b83645b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringDemolition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
