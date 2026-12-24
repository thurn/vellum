// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Fumes {3}{B}
//! Instant
//!
//! Target creature gets -4/-2 until end of turn.
// End of the generated card header.
// Provisional (unread fb508ab2ecbf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatalFumes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
