// Generated from the card store by `just card header`: notes go below the end marker.
//! Lash of Malice {B}
//! Instant
//!
//! Target creature gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 642a79175f6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LashOfMalice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
