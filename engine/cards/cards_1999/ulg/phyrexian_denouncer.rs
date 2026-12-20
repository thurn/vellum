// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Denouncer {1}{B}
//! Creature — Phyrexian Carrier, 1/1
//!
//! {T}, Sacrifice this creature: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 126f32c59523: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianDenouncer
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
