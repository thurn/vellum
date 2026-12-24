// Generated from the card store by `just card header`: notes go below the end marker.
//! Bull Rush {R}
//! Instant
//!
//! Target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 070234763a6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BullRush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
