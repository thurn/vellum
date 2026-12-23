// Generated from the card store by `just card header`: notes go below the end marker.
//! Overkill {2}{B}
//! Instant
//!
//! Target creature gets -0/-9999 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overkill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPtLarge(0, -9999)],
            Duration::EndOfTurn,
        ))])
    .card();
