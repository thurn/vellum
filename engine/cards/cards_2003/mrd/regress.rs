// Generated from the card store by `just card header`: notes go below the end marker.
//! Regress {2}{U}
//! Instant
//!
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Phase draft 9236b8caad0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regress
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&return_to_hand(target()))])
    .card();
