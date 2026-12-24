// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis of the Heavens {1}{W}
//! Instant
//!
//! Target creature gets +1/+7 until end of turn.
// End of the generated card header.
// Provisional (unread 7856bbb5e2e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisOfTheHeavens
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 7)],
            Duration::EndOfTurn,
        ))])
    .card();
