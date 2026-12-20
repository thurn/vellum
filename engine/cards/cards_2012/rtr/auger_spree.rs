// Generated from the card store by `just card header`: notes go below the end marker.
//! Auger Spree {1}{B}{R}
//! Instant
//!
//! Target creature gets +4/-4 until end of turn.
// End of the generated card header.
// Phase draft 9c0da1768181: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AugerSpree
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, -4)],
            Duration::EndOfTurn,
        ))])
    .card();
