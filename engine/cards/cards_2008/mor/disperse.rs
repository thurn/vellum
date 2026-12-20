// Generated from the card store by `just card header`: notes go below the end marker.
//! Disperse {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand.
// End of the generated card header.
// Phase draft beed47c138e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disperse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
