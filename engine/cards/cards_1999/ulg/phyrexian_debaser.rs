// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Debaser {3}{B}
//! Creature — Phyrexian Carrier, 2/2
//!
//! Flying
//! {T}, Sacrifice this creature: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft ecb32e341273: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianDebaser
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
