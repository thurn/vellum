// Generated from the card store by `just card header`: notes go below the end marker.
//! Lash of Thorns {B}
//! Instant
//!
//! Target creature gets +2/+1 and gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 7cde133eef99: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LashOfThorns
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
