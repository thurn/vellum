// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Speed {R}
//! Instant — Arcane
//!
//! Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread e1a1740d3b01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalSpeed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
