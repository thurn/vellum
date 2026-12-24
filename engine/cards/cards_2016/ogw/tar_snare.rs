// Generated from the card store by `just card header`: notes go below the end marker.
//! Tar Snare {2}{B}
//! Instant
//!
//! Target creature gets -3/-2 until end of turn.
// End of the generated card header.
// Provisional (unread f2584f92d4ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TarSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
