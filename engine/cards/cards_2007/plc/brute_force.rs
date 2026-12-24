// Generated from the card store by `just card header`: notes go below the end marker.
//! Brute Force {R}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread ea05d8d8acc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BruteForce
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
