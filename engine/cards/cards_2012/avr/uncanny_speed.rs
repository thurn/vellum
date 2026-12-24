// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncanny Speed {1}{R}
//! Instant
//!
//! Target creature gets +3/+0 and gains haste until end of turn.
// End of the generated card header.
// Provisional (unread def2296e5d43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncannySpeed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
