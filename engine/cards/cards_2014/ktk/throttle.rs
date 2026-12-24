// Generated from the card store by `just card header`: notes go below the end marker.
//! Throttle {4}{B}
//! Instant
//!
//! Target creature gets -4/-4 until end of turn.
// End of the generated card header.
// Provisional (unread bb9e45438f1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Throttle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, -4)],
            Duration::EndOfTurn,
        ))])
    .card();
