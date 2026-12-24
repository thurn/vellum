// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Strike {1}{R}
//! Instant
//!
//! Target creature gets +1/-1 and gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 97b676de7a4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, -1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
