// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Defiler {2}{B}{B}
//! Creature — Phyrexian Carrier, 3/3
//!
//! {T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread b0bb1fdb3b5e, rulings, ui): `just set debt` says what is left to settle.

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
