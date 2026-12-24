// Generated from the card store by `just card header`: notes go below the end marker.
//! Disorient {3}{U}
//! Instant
//!
//! Target creature gets -7/-0 until end of turn.
// End of the generated card header.
// Provisional (unread e0227154480f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disorient
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-7, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
