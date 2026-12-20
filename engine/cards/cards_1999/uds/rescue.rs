// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue {U}
//! Instant
//!
//! Return target permanent you control to its owner's hand.
// End of the generated card header.
// Phase draft 7da358f852da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rescue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Whose(&Players::You),
        ))
        .effect(&return_to_hand(target()))])
    .card();
