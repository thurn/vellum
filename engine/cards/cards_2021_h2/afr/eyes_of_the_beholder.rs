// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyes of the Beholder {4}{B}{B}
//! Instant
//!
//! Target creature gets -11/-11 until end of turn.
// End of the generated card header.
// Provisional (unread 5f5e1bf25137, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyesOfTheBeholder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-11, -11)],
            Duration::EndOfTurn,
        ))])
    .card();
