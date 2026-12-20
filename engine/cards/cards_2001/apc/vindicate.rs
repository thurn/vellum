// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindicate {1}{W}{B}
//! Sorcery
//!
//! Destroy target permanent.
// End of the generated card header.
// Phase draft 73734fa53e18: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vindicate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target()))])
    .card();
