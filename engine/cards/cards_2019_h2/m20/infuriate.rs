// Generated from the card store by `just card header`: notes go below the end marker.
//! Infuriate {R}
//! Instant
//!
//! Target creature gets +3/+2 until end of turn.
// End of the generated card header.
// Provisional (unread d1a71b2183ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Infuriate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
