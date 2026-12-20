// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis of the Heavens {1}{W}
//! Instant
//!
//! Target creature gets +1/+7 until end of turn.
// End of the generated card header.
// Phase draft 7856bbb5e2e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisOfTheHeavens
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 7)],
            Duration::EndOfTurn,
        ))])
    .card();
