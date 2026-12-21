// Generated from the card store by `just card header`: notes go below the end marker.
//! Scour from Existence {7}
//! Instant
//!
//! Exile target permanent.
// End of the generated card header.
// Phase draft 68bd6fb0cbed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourFromExistence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&exile(target()))])
    .card();
