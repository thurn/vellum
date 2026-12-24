// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of Oaks {3}{G}
//! Instant
//!
//! Target creature gets +7/+7 until end of turn.
// End of the generated card header.
// Provisional (unread 6f4b29f5df41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfOaks
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(7, 7)],
            Duration::EndOfTurn,
        ))])
    .card();
