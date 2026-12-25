// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutagenic Growth {G/P}
//! Instant
//!
//! ({G/P} can be paid with either {G} or 2 life.)
//! Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 27263eac1743, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MutagenicGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
