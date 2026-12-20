// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Defiler {2}{B}{B}
//! Creature — Phyrexian Carrier, 3/3
//!
//! {T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Phase draft b0bb1fdb3b5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianDefiler
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
