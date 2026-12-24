// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Ferocity {1}{G}
//! Instant
//!
//! Target creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread 1d6f00f9773b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralFerocity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
