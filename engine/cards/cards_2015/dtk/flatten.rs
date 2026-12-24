// Generated from the card store by `just card header`: notes go below the end marker.
//! Flatten {3}{B}
//! Instant
//!
//! Target creature gets -4/-4 until end of turn.
// End of the generated card header.
// Provisional (unread 65f9ca092908, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flatten
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, -4)],
            Duration::EndOfTurn,
        ))])
    .card();
