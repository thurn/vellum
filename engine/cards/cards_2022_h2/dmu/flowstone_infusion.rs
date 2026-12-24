// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Infusion {R}
//! Instant
//!
//! Target creature gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread c7ae59218150, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneInfusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
