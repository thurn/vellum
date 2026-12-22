// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Pyrohelix {1}{R}
//! Instant
//!
//! Chandra's Pyrohelix deals 2 damage divided as you choose among one or two targets.
// End of the generated card header.
// Phase draft e9711f486c8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasPyrohelix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 2))
        .effect(&deal_divided(2))])
    .card();
