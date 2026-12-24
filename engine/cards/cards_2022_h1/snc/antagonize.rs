// Generated from the card store by `just card header`: notes go below the end marker.
//! Antagonize {1}{R}
//! Instant
//!
//! Target creature gets +4/+3 until end of turn.
// End of the generated card header.
// Provisional (unread b7d0c189367e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Antagonize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
