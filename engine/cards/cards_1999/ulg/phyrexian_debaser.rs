// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Debaser {3}{B}
//! Creature — Phyrexian Carrier, 2/2
//!
//! Flying
//! {T}, Sacrifice this creature: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread ecb32e341273, rulings, ui): `just set debt` says what is left to settle.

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
