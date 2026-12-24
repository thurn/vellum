// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Remedy {1}{B}
//! Instant
//!
//! Target creature gets +1/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 1ae07afcd1f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkRemedy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
