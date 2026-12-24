// Generated from the card store by `just card header`: notes go below the end marker.
//! Wring Flesh {B}
//! Instant
//!
//! Target creature gets -3/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 0f431d9b63c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WringFlesh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
