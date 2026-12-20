// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Twister {4}{G}{G}
//! Sorcery
//!
//! Destroy target permanent.
// End of the generated card header.
// Phase draft 7132024f214f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertTwister
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target()))])
    .card();
