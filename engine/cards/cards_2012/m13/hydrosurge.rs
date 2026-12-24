// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydrosurge {U}
//! Instant
//!
//! Target creature gets -5/-0 until end of turn.
// End of the generated card header.
// Provisional (unread e3789c2ccbc3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hydrosurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-5, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
