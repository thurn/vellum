// Generated from the card store by `just card header`: notes go below the end marker.
//! Disfigure {B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread cc6854447a89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disfigure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
